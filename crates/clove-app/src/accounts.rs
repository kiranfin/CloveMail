//! The added addresses: the database holds them, the Credential Manager their passwords,
//! and the two are changed together.

use std::{fs, path::Path, sync::Arc};

use clove_core::mail::{Account, AccountId, AccountSettings};
use clove_store::{MailStore, StoreError};
use clove_sync::SecretString;

use crate::services::Servers;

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
    /// It cannot be read.
    Unreadable,
}

/// The addresses and what keeps them.
pub struct AccountBook {
    /// `None` if the database cannot be used; then nothing can be added either.
    store: Option<MailStore>,
    servers: Arc<dyn Servers>,
    accounts: Vec<Account>,
    broken: Option<Broken>,
}

fn open(database: &Path) -> clove_store::Result<(MailStore, Vec<Account>)> {
    if let Some(folder) = database.parent() {
        // A folder that cannot be made shows when the database is opened.
        if let Err(error) = fs::create_dir_all(folder) {
            tracing::warn!(%error, "no folder for the database");
        }
    }
    let store = MailStore::open(database)?;
    let accounts = store.accounts()?;
    Ok((store, accounts))
}

impl AccountBook {
    /// Opens the database. One that cannot be used stays as it is.
    #[must_use]
    pub fn open(database: &Path, servers: Arc<dyn Servers>) -> Self {
        let (store, accounts, broken) = match open(database) {
            Ok((store, accounts)) => (Some(store), accounts, None),
            Err(error) => {
                tracing::warn!(%error, "the database cannot be used");
                let broken = match error {
                    StoreError::Newer => Broken::Newer,
                    _ => Broken::Unreadable,
                };
                (None, Vec::new(), Some(broken))
            }
        };
        Self {
            store,
            servers,
            accounts,
            broken,
        }
    }

    /// Every account, in the order they were added.
    #[must_use]
    pub fn accounts(&self) -> &[Account] {
        &self.accounts
    }

    /// Why nothing can be shown or added, if so.
    #[must_use]
    pub fn broken(&self) -> Option<Broken> {
        self.broken
    }

    /// The servers, for a connection test.
    #[must_use]
    pub fn servers(&self) -> Arc<dyn Servers> {
        Arc::clone(&self.servers)
    }

    /// Saves a new account, or what changed about the account `id`. Without a `password`
    /// the saved one stays.
    ///
    /// # Errors
    ///
    /// If it could not be saved.
    pub fn save(
        &mut self,
        id: Option<AccountId>,
        settings: &AccountSettings,
        password: Option<&SecretString>,
    ) -> Result<(), BookError> {
        if let Some(password) = password {
            let saved = self.servers.save_password(settings, password);
            saved.map_err(|_| BookError::Password)?;
        }
        let before = self.accounts.iter().find(|a| Some(a.id) == id);
        let before = before.map(|a| a.settings.clone());
        if let Err(error) = self.write(id, settings) {
            tracing::warn!(%error, "the account cannot be saved");
            // A password without its account would stay behind unseen.
            if before.is_none() {
                self.forget_password(settings);
            }
            return Err(BookError::Database);
        }
        if let Some(before) = before.filter(|before| !before.shares_login(settings)) {
            self.forget_password(&before);
        }
        self.reload()
    }

    /// Removes an account, its password and its local mails. Nothing on the server changes.
    ///
    /// # Errors
    ///
    /// If it could not be removed.
    pub fn remove(&mut self, id: AccountId) -> Result<(), BookError> {
        let Some(account) = self.accounts.iter().find(|a| a.id == id) else {
            return Ok(());
        };
        let deleted = self.servers.delete_password(&account.settings);
        deleted.map_err(|_| BookError::Password)?;
        let store = self.store.as_mut().ok_or(BookError::Database)?;
        store.remove_account(id).map_err(|error| {
            tracing::warn!(%error, "the account cannot be removed");
            BookError::Database
        })?;
        self.reload()
    }

    fn write(
        &mut self,
        id: Option<AccountId>,
        settings: &AccountSettings,
    ) -> clove_store::Result<()> {
        // Without a database nothing can be asked for that would be written.
        let Some(store) = self.store.as_mut() else {
            return Err(StoreError::Damaged);
        };
        match id {
            Some(id) => store.update_account(&Account {
                id,
                settings: settings.clone(),
            }),
            None => store.add_account(settings).map(|_| ()),
        }
    }

    fn forget_password(&self, account: &AccountSettings) {
        if let Err(error) = self.servers.delete_password(account) {
            tracing::warn!(%error, "an unused password stays");
        }
    }

    fn reload(&mut self) -> Result<(), BookError> {
        let store = self.store.as_ref().ok_or(BookError::Database)?;
        self.accounts = store.accounts().map_err(|error| {
            tracing::warn!(%error, "the accounts cannot be read");
            BookError::Database
        })?;
        Ok(())
    }
}
