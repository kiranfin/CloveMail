//! The added addresses: the database holds them, the Credential Manager their secrets,
//! and the two are changed together.

use std::{collections::HashMap, fs, path::Path, sync::Arc};

use clove_core::{
    compose::{Identity, identities},
    mail::{Account, AccountId, AccountSettings, SendSettings, SendWay, SignIn},
};
use clove_store::{MailStore, StoreError};
use clove_sync::{ConnectError, SecretString, SyncError, SyncEvent, SyncState, Tokens};

use crate::servers::Servers;

/// What an account was newly given to log in with.
#[derive(Clone)]
pub enum NewSecret {
    /// A typed password.
    Password(SecretString),
    /// A finished Microsoft login.
    Login(Tokens),
}

/// Why a change to the addresses did not happen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookError {
    /// The Credential Manager failed.
    Password,
    /// The database failed.
    Database,
}

/// Why the database cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Broken {
    /// A newer Clove Mail wrote it.
    Newer,
    /// Parts of the file are unreadable. It can be made anew.
    Damaged,
    /// It could not be brought up to this version.
    NotUpgraded,
    /// It cannot be used for another reason, such as a full disk.
    Unreadable,
}

/// The state of an address whose login through the browser is not valid any more.
pub const EXPIRED: SyncState = SyncState::Failed(SyncError::Connect(ConnectError::Expired));

/// The addresses and what keeps them.
pub struct AccountBook {
    /// `None` if the database cannot be used; then nothing can be added either.
    store: Option<MailStore>,
    servers: Arc<dyn Servers>,
    accounts: Vec<Account>,
    /// How each account writes mails.
    sending: HashMap<AccountId, SendSettings>,
    broken: Option<Broken>,
    /// What the sync last said about each account.
    states: HashMap<AccountId, SyncState>,
}

type Sending = HashMap<AccountId, SendSettings>;

fn read(store: &MailStore) -> clove_store::Result<(Vec<Account>, Sending)> {
    let accounts = store.accounts()?;
    let sending = accounts
        .iter()
        .map(|account| Ok((account.id, store.send_settings(account.id)?)))
        .collect::<clove_store::Result<_>>()?;
    Ok((accounts, sending))
}

fn open(database: &Path) -> clove_store::Result<(MailStore, (Vec<Account>, Sending))> {
    if let Some(folder) = database.parent() {
        // A folder that cannot be made shows when the database is opened.
        if let Err(error) = fs::create_dir_all(folder) {
            tracing::warn!(%error, "no folder for the database");
        }
    }
    let store = MailStore::open(database)?;
    let read = read(&store)?;
    Ok((store, read))
}

impl AccountBook {
    /// Opens the database. One that cannot be used stays as it is.
    #[must_use]
    pub fn open(database: &Path, servers: Arc<dyn Servers>) -> Self {
        let (store, (accounts, sending), broken) = match open(database) {
            Ok((store, read)) => (Some(store), read, None),
            Err(error) => {
                tracing::warn!(%error, "the database cannot be used");
                let broken = match error {
                    StoreError::Newer => Broken::Newer,
                    StoreError::Damaged => Broken::Damaged,
                    StoreError::Upgrade(_) => Broken::NotUpgraded,
                    _ => Broken::Unreadable,
                };
                (None, (Vec::new(), HashMap::new()), Some(broken))
            }
        };
        Self {
            store,
            servers,
            accounts,
            sending,
            broken,
            states: HashMap::new(),
        }
    }

    /// Every account, in the order the user put them in.
    #[must_use]
    pub fn accounts(&self) -> &[Account] {
        &self.accounts
    }

    /// How an account writes mails.
    #[must_use]
    pub fn sending(&self, id: AccountId) -> SendSettings {
        self.sending.get(&id).cloned().unwrap_or_default()
    }

    /// Whether an account sends through Microsoft Graph. Asked anew each time, since the
    /// outbox switches it on its own thread.
    #[must_use]
    pub fn sends_by_graph(&self, id: AccountId) -> bool {
        let way = self.store.as_ref().map(|store| store.send_way(id));
        matches!(way, Some(Ok(SendWay::Graph)))
    }

    /// Every account with how it writes mails, in their order.
    #[must_use]
    pub fn senders(&self) -> Vec<(Account, SendSettings)> {
        let accounts = self.accounts.iter();
        accounts
            .map(|account| (account.clone(), self.sending(account.id)))
            .collect()
    }

    /// Every address a mail can be written from.
    #[must_use]
    pub fn identities(&self) -> Vec<Identity> {
        let senders = self.senders();
        identities(senders.iter().map(|(account, send)| (account, send)))
    }

    /// Why nothing can be shown or added, if so.
    #[must_use]
    pub fn broken(&self) -> Option<Broken> {
        self.broken
    }

    /// Takes in that a look through the whole file found it damaged.
    pub fn note_damaged(&mut self) {
        self.broken = Some(Broken::Damaged);
    }

    /// The servers, for a connection test.
    #[must_use]
    pub fn servers(&self) -> Arc<dyn Servers> {
        Arc::clone(&self.servers)
    }

    /// What the sync last said about an account.
    #[must_use]
    pub fn state(&self, id: AccountId) -> Option<SyncState> {
        self.states.get(&id).copied()
    }

    /// The addresses that only a new login in the browser brings back.
    pub fn expired(&self) -> impl Iterator<Item = &Account> {
        let all = self.accounts.iter();
        all.filter(|account| self.state(account.id) == Some(EXPIRED))
    }

    /// Takes in news of the sync.
    pub fn note(&mut self, event: SyncEvent) {
        // News about an account that was just removed may still be on their way.
        let known = self.accounts.iter().any(|a| a.id == event.account);
        if known && event.state != SyncState::FoldersChanged {
            self.states.insert(event.account, event.state);
        }
        if known && matches!(event.state, SyncState::UpToDate { .. }) {
            self.note_synced(event.account);
        }
    }

    /// Keeps when an address was up to date, so that the age of its mails can be said.
    fn note_synced(&mut self, id: AccountId) {
        let Some(store) = self.store.as_mut() else {
            return;
        };
        let now = jiff::Timestamp::now().as_second();
        if let Err(error) = store.set_synced(id, now) {
            tracing::warn!(%error, "the time of the fetch is not kept");
        }
    }

    /// Has every account kept up to date.
    pub fn watch_all(&mut self) {
        for account in self.accounts.clone() {
            self.watch(account);
        }
    }

    /// Starts the fetching of one account anew, such as after it stopped.
    pub fn watch_again(&mut self, id: AccountId) {
        if let Some(account) = self.accounts.iter().find(|a| a.id == id).cloned() {
            self.watch(account);
        }
    }

    fn watch(&mut self, account: Account) {
        let proof = self.servers.proof(&account.settings);
        if let Ok(Some(proof)) = proof {
            self.states.remove(&account.id);
            self.servers.watch(account, proof);
        } else {
            // Without something to log in with nothing is tried, and what ran before must stop.
            self.servers.forget(account.id);
            // A login that is gone is as good as an expired one.
            let gone = matches!(proof, Ok(None)) && account.settings.sign_in == SignIn::Microsoft;
            let none = if gone {
                EXPIRED
            } else {
                SyncState::Failed(SyncError::NoPassword)
            };
            self.states.insert(account.id, none);
        }
    }

    /// Saves a new account, or what changed about the account `id`. Without a `secret` the
    /// saved one stays.
    ///
    /// # Errors
    ///
    /// If it could not be saved.
    pub fn save(
        &mut self,
        id: Option<AccountId>,
        settings: &AccountSettings,
        send: &SendSettings,
        secret: Option<NewSecret>,
    ) -> Result<(), BookError> {
        let before = self.accounts.iter().find(|a| Some(a.id) == id);
        let before = before.map(|a| a.settings.clone());
        // Another way to log in leaves nothing of the old one behind.
        if let Some(before) = before.as_ref().filter(|b| b.sign_in != settings.sign_in) {
            self.forget_secrets(before);
        }
        let saved = match secret {
            Some(NewSecret::Password(password)) => self.servers.save_password(settings, &password),
            Some(NewSecret::Login(tokens)) => self.servers.save_login(settings, tokens),
            None => Ok(()),
        };
        saved.map_err(|_| BookError::Password)?;
        let saved = match self.write(id, settings, send) {
            Ok(saved) => saved,
            Err(error) => {
                tracing::warn!(%error, "the account cannot be saved");
                // A password without its account would stay behind unseen.
                if before.is_none() {
                    self.forget_secrets(settings);
                }
                return Err(BookError::Database);
            }
        };
        // Another mailbox or login tries its server for sending first again.
        let other =
            |b: &AccountSettings| !b.shares_login(settings) || b.sign_in != settings.sign_in;
        if before.as_ref().is_some_and(other) {
            self.send_by_server(saved)?;
        }
        if let Some(before) = before.filter(|before| !before.shares_login(settings)) {
            self.forget_secrets(&before);
            self.forget_mails(saved)?;
        }
        self.reload()?;
        // Also without a change: saving is how a stopped sync is started again.
        self.watch(Account {
            id: saved,
            settings: settings.clone(),
        });
        Ok(())
    }

    /// Puts the account `from` where `to` stands, and the ones between move up or down.
    ///
    /// # Errors
    ///
    /// If the new order cannot be saved.
    pub fn move_account(&mut self, from: AccountId, to: AccountId) -> Result<(), BookError> {
        let mut order: Vec<AccountId> = self.accounts.iter().map(|account| account.id).collect();
        let place = |order: &[AccountId], id| order.iter().position(|&other| other == id);
        let (Some(was), Some(now)) = (place(&order, from), place(&order, to)) else {
            return Ok(());
        };
        order.remove(was);
        order.insert(now, from);
        let store = self.store.as_mut().ok_or(BookError::Database)?;
        store.order_accounts(&order).map_err(|error| {
            tracing::warn!(%error, "the order of the accounts stays");
            BookError::Database
        })?;
        self.reload()
    }

    /// Removes an account, its password and its local mails. Nothing on the server changes.
    /// What the spam filter learned from it stays, unless `forget` says not.
    ///
    /// # Errors
    ///
    /// If it could not be removed.
    pub fn remove(&mut self, id: AccountId, forget: bool) -> Result<(), BookError> {
        let Some(account) = self.accounts.iter().find(|a| a.id == id) else {
            return Ok(());
        };
        let deleted = self.servers.delete_secrets(&account.settings);
        deleted.map_err(|_| BookError::Password)?;
        let store = self.store.as_mut().ok_or(BookError::Database)?;
        let forgotten = if forget {
            store.forget_learned(Some(id))
        } else {
            Ok(())
        };
        forgotten
            .and_then(|()| store.remove_account(id))
            .map_err(|error| {
                tracing::warn!(%error, "the account cannot be removed");
                BookError::Database
            })?;
        self.servers.forget(id);
        self.states.remove(&id);
        self.reload()
    }

    /// Drops the local mails of an account that now points at another mailbox.
    fn forget_mails(&mut self, id: AccountId) -> Result<(), BookError> {
        // The sync of the old mailbox must not bring them back.
        self.servers.forget(id);
        let store = self.store.as_mut().ok_or(BookError::Database)?;
        store.forget_mails(id).map_err(|error| {
            tracing::warn!(%error, "the old mails stay");
            BookError::Database
        })
    }

    fn send_by_server(&mut self, id: AccountId) -> Result<(), BookError> {
        let store = self.store.as_mut().ok_or(BookError::Database)?;
        store.set_send_way(id, SendWay::Smtp).map_err(|error| {
            tracing::warn!(%error, "the way of sending stays");
            BookError::Database
        })
    }

    fn write(
        &mut self,
        id: Option<AccountId>,
        settings: &AccountSettings,
        send: &SendSettings,
    ) -> clove_store::Result<AccountId> {
        // Without a database nothing can be asked for that would be written.
        let Some(store) = self.store.as_mut() else {
            return Err(StoreError::Damaged);
        };
        let id = match id {
            Some(id) => {
                let account = Account {
                    id,
                    settings: settings.clone(),
                };
                store.update_account(&account).map(|()| id)?
            }
            None => store.add_account(settings)?,
        };
        store.set_send_settings(id, send)?;
        Ok(id)
    }

    fn forget_secrets(&self, account: &AccountSettings) {
        if let Err(error) = self.servers.delete_secrets(account) {
            tracing::warn!(%error, "an unused secret stays");
        }
    }

    fn reload(&mut self) -> Result<(), BookError> {
        let store = self.store.as_ref().ok_or(BookError::Database)?;
        (self.accounts, self.sending) = read(store).map_err(|error| {
            tracing::warn!(%error, "the accounts cannot be read");
            BookError::Database
        })?;
        Ok(())
    }
}
