//! What the app reaches outside its window: the mail servers, the sync and the Credential
//! Manager. A test puts its own in their place, so that it never touches a real one.

#[cfg(feature = "driver")]
mod local_releases;
mod updates;

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, PoisonError, atomic::AtomicBool},
};

use clove_core::{
    compose::DraftId,
    mail::{Account, AccountId, AccountSettings, FolderId, MessageKey, Server, SignIn},
    search::SearchQuery,
};
use clove_sync::{
    ConnectError, Connector, Events, Fetched, FetchedFiles, FolderEdit, Loaded, LoginError,
    PendingLogin, Proof, Provider, Searched, SecretString, Syncer, TokenKeeper, Tokens, Uploading,
    Vault, VaultError, WebPicture,
};

use crate::comfort::Comfort;

pub use updates::{Installer, UpdateServices};

/// How Microsoft knows the app. Put in at build time; a build without it offers no
/// Microsoft login. GitHub hands an unset variable over as an empty one.
const MICROSOFT_CLIENT: Option<&str> = option_env!("CLOVE_MS_CLIENT_ID");

fn microsoft_client() -> Option<&'static str> {
    MICROSOFT_CLIENT.filter(|id| !id.is_empty())
}

/// Mail servers and saved passwords.
pub trait Servers: Send + Sync {
    /// Logs in and out again. May take long, so it is not for the window thread.
    ///
    /// # Errors
    ///
    /// Says why there is no login.
    fn check(&self, account: &AccountSettings, proof: &Proof) -> Result<(), ConnectError>;

    /// Logs in at the server for sending and out again, without sending anything. May take
    /// long, so it is not for the window thread.
    ///
    /// # Errors
    ///
    /// Says why there is no login.
    fn check_sending(
        &self,
        account: &AccountSettings,
        server: &Server,
        proof: &Proof,
    ) -> Result<(), ConnectError>;

    /// Saves the password of an account.
    ///
    /// # Errors
    ///
    /// If it cannot be saved.
    fn save_password(
        &self,
        account: &AccountSettings,
        password: &SecretString,
    ) -> Result<(), VaultError>;

    /// The saved password of an account.
    ///
    /// # Errors
    ///
    /// If it cannot be read.
    fn password(&self, account: &AccountSettings) -> Result<Option<SecretString>, VaultError>;

    /// Removes the password and the Microsoft login of an account.
    ///
    /// # Errors
    ///
    /// If they cannot be removed.
    fn delete_secrets(&self, account: &AccountSettings) -> Result<(), VaultError>;

    /// Whether this build can log in at Microsoft.
    fn offers_microsoft(&self) -> bool;

    /// Starts the Microsoft login for `address`; `page` is what the browser says at the end.
    /// With `graph` it also asks to be allowed to send through Microsoft Graph.
    ///
    /// # Errors
    ///
    /// If it cannot be started.
    fn sign_in(&self, address: &str, page: &str, graph: bool) -> Result<PendingLogin, LoginError>;

    /// Saves a finished Microsoft login.
    ///
    /// # Errors
    ///
    /// If it cannot be saved.
    fn save_login(&self, account: &AccountSettings, tokens: Tokens) -> Result<(), VaultError>;

    /// What a saved account logs in with, `None` if nothing is saved for it.
    ///
    /// # Errors
    ///
    /// If it cannot be read.
    fn proof(&self, account: &AccountSettings) -> Result<Option<Proof>, VaultError>;

    /// Keeps the inbox of an account up to date from now on.
    fn watch(&self, account: Account, proof: Proof);

    /// Stops doing so.
    fn forget(&self, account: AccountId);

    /// The news of the sync, for the one window that asks first.
    fn events(&self) -> Option<Events>;

    /// Fetches the content of a mail of a watched account into the database.
    fn load(&self, account: AccountId, key: MessageKey) -> Loaded;

    /// Says that changes wait in the database for the server of an account.
    fn push(&self, account: AccountId);

    /// Looks at one folder of a watched account now.
    fn check_folder(&self, account: AccountId, folder: FolderId) -> Loaded;

    /// Has the server of a watched account look for the words of `query`, until `stop` is
    /// set.
    fn search(&self, account: AccountId, query: SearchQuery, stop: Arc<AtomicBool>) -> Searched;

    /// Makes, renames or removes a folder of a watched account.
    fn edit_folder(&self, account: AccountId, edit: FolderEdit) -> Loaded;

    /// Fetches the files in some parts of a mail.
    fn files(&self, account: AccountId, key: MessageKey, parts: Vec<u32>) -> FetchedFiles;

    /// Fetches a mail as the server has it.
    fn whole(&self, account: AccountId, key: MessageKey) -> Fetched;

    /// How many mails waited when the app was closed last, and are drafts again.
    fn held_back(&self) -> usize;

    /// Says that a mail was put into the outbox, or is due again.
    fn send(&self);

    /// Puts a saved draft into the drafts folder of its account.
    fn upload_draft(&self, draft: DraftId) -> Uploading;

    /// Says that server copies of drafts wait in the database to be removed.
    fn tidy(&self);

    /// Fetches pictures from the web, only ever after a click. May take long, so it is not
    /// for the window thread.
    fn pictures(&self, addresses: &[String]) -> Vec<WebPicture>;
}

/// The real servers and the Windows Credential Manager.
pub struct Live {
    vault: Vault,
    syncer: Syncer,
    events: Mutex<Option<Events>>,
    /// One per Microsoft account, by user and server, so that two never renew at once.
    logins: Mutex<HashMap<String, Arc<TokenKeeper>>>,
}

impl Live {
    /// Keeps passwords under `service` and mails in `database`.
    #[must_use]
    pub fn new(service: &str, database: PathBuf) -> Self {
        let (sender, events) = clove_sync::events();
        Self {
            vault: Vault::named(service),
            syncer: Syncer::start(database, sender),
            events: Mutex::new(Some(events)),
            logins: Mutex::default(),
        }
    }

    fn logins(&self) -> MutexGuard<'_, HashMap<String, Arc<TokenKeeper>>> {
        self.logins.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The login of a saved account, `None` without one or in a build that cannot use it.
    fn keeper(&self, account: &AccountSettings) -> Result<Option<Arc<TokenKeeper>>, VaultError> {
        if let Some(keeper) = self.logins().get(&login_name(account)) {
            return Ok(Some(Arc::clone(keeper)));
        }
        let Some(client) = microsoft_client() else {
            return Ok(None);
        };
        if self.vault.load_token(account)?.is_none() {
            return Ok(None);
        }
        let provider = Provider::microsoft(client);
        let keeper = TokenKeeper::new(provider, self.vault.clone(), account.clone());
        let keeper = Arc::new(keeper);
        self.logins()
            .insert(login_name(account), Arc::clone(&keeper));
        Ok(Some(keeper))
    }
}

fn login_name(account: &AccountSettings) -> String {
    format!("{} at {}", account.user, account.server.host)
}

impl Servers for Live {
    fn check(&self, account: &AccountSettings, proof: &Proof) -> Result<(), ConnectError> {
        Connector::new()?.check(account, proof)
    }

    fn check_sending(
        &self,
        account: &AccountSettings,
        server: &Server,
        proof: &Proof,
    ) -> Result<(), ConnectError> {
        Connector::new()?.check_sending(account, server, proof)
    }

    fn save_password(
        &self,
        account: &AccountSettings,
        password: &SecretString,
    ) -> Result<(), VaultError> {
        self.vault.save(account, password)
    }

    fn password(&self, account: &AccountSettings) -> Result<Option<SecretString>, VaultError> {
        self.vault.load(account)
    }

    fn delete_secrets(&self, account: &AccountSettings) -> Result<(), VaultError> {
        self.logins().remove(&login_name(account));
        self.vault.delete(account)?;
        self.vault.delete_token(account)
    }

    fn offers_microsoft(&self) -> bool {
        microsoft_client().is_some()
    }

    fn sign_in(&self, address: &str, page: &str, graph: bool) -> Result<PendingLogin, LoginError> {
        let client = microsoft_client().ok_or(LoginError::Refused)?;
        let mut provider = Provider::microsoft(client);
        if graph {
            provider = provider.allowing_graph();
        }
        clove_sync::sign_in(provider, address, page)
    }

    fn save_login(&self, account: &AccountSettings, tokens: Tokens) -> Result<(), VaultError> {
        // Only a build with the client id got these tokens.
        let client = microsoft_client().unwrap_or_default();
        let provider = Provider::microsoft(client);
        let vault = self.vault.clone();
        let keeper = TokenKeeper::after_login(provider, vault, account.clone(), tokens)?;
        self.logins().insert(login_name(account), Arc::new(keeper));
        Ok(())
    }

    fn proof(&self, account: &AccountSettings) -> Result<Option<Proof>, VaultError> {
        Ok(match account.sign_in {
            SignIn::Password => self.vault.load(account)?.map(Proof::from),
            SignIn::Microsoft => self.keeper(account)?.map(Proof::Login),
        })
    }

    fn watch(&self, account: Account, proof: Proof) {
        self.syncer.watch(account, proof);
    }

    fn forget(&self, account: AccountId) {
        self.syncer.forget(account);
    }

    fn events(&self) -> Option<Events> {
        let mut events = self.events.lock().unwrap_or_else(PoisonError::into_inner);
        events.take()
    }

    fn load(&self, account: AccountId, key: MessageKey) -> Loaded {
        self.syncer.load(account, key)
    }

    fn push(&self, account: AccountId) {
        self.syncer.push(account);
    }

    fn check_folder(&self, account: AccountId, folder: FolderId) -> Loaded {
        self.syncer.check_folder(account, folder)
    }

    fn search(&self, account: AccountId, query: SearchQuery, stop: Arc<AtomicBool>) -> Searched {
        self.syncer.search(account, query, stop)
    }

    fn edit_folder(&self, account: AccountId, edit: FolderEdit) -> Loaded {
        self.syncer.edit_folder(account, edit)
    }

    fn files(&self, account: AccountId, key: MessageKey, parts: Vec<u32>) -> FetchedFiles {
        self.syncer.files(account, key, parts)
    }

    fn whole(&self, account: AccountId, key: MessageKey) -> Fetched {
        self.syncer.whole(account, key)
    }

    fn held_back(&self) -> usize {
        self.syncer.held_back()
    }

    fn send(&self) {
        self.syncer.send();
    }

    fn upload_draft(&self, draft: DraftId) -> Uploading {
        self.syncer.upload_draft(draft)
    }

    fn tidy(&self) {
        self.syncer.tidy();
    }

    fn pictures(&self, addresses: &[String]) -> Vec<WebPicture> {
        clove_sync::web_pictures(addresses)
    }
}

/// What a window of the app works with besides its settings.
pub struct Services {
    /// Asks what Windows is set to, at the start and when the window comes to the front.
    pub ask_windows: Arc<dyn Fn() -> Comfort>,
    /// The file of the mail database.
    pub database: PathBuf,
    /// Servers and passwords.
    pub servers: Arc<dyn Servers>,
    /// Newer versions of the program and Setup.
    pub updates: UpdateServices,
}
