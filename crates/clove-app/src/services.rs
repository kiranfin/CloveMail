//! What the app reaches outside its window: the mail servers, the sync and the Credential
//! Manager. A test puts its own in their place, so that it never touches a real one.

use std::{
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
};

use clove_core::{
    compose::DraftId,
    mail::{Account, AccountId, AccountSettings, MessageKey, Server},
};
use clove_sync::{
    ConnectError, Connector, Events, Fetched, FetchedFiles, Loaded, SecretString, Syncer,
    Uploading, Vault, VaultError, WebPicture,
};

/// Mail servers and saved passwords.
pub trait Servers: Send + Sync {
    /// Logs in and out again. May take long, so it is not for the window thread.
    ///
    /// # Errors
    ///
    /// Says why there is no login.
    fn check(&self, account: &AccountSettings, password: &SecretString)
    -> Result<(), ConnectError>;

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
        password: &SecretString,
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

    /// Removes the password of an account.
    ///
    /// # Errors
    ///
    /// If it cannot be removed.
    fn delete_password(&self, account: &AccountSettings) -> Result<(), VaultError>;

    /// Keeps the inbox of an account up to date from now on.
    fn watch(&self, account: Account, password: SecretString);

    /// Stops doing so.
    fn forget(&self, account: AccountId);

    /// The news of the sync, for the one window that asks first.
    fn events(&self) -> Option<Events>;

    /// Fetches the content of a mail of a watched account into the database.
    fn load(&self, account: AccountId, key: MessageKey) -> Loaded;

    /// Says that changes wait in the database for the server of an account.
    fn push(&self, account: AccountId);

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
        }
    }
}

impl Servers for Live {
    fn check(
        &self,
        account: &AccountSettings,
        password: &SecretString,
    ) -> Result<(), ConnectError> {
        Connector::new()?.check(account, &password.clone().into())
    }

    fn check_sending(
        &self,
        account: &AccountSettings,
        server: &Server,
        password: &SecretString,
    ) -> Result<(), ConnectError> {
        Connector::new()?.check_sending(account, server, &password.clone().into())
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

    fn delete_password(&self, account: &AccountSettings) -> Result<(), VaultError> {
        self.vault.delete(account)
    }

    fn watch(&self, account: Account, password: SecretString) {
        self.syncer.watch(account, password);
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
    /// The file of the mail database.
    pub database: PathBuf,
    /// Servers and passwords.
    pub servers: Arc<dyn Servers>,
}
