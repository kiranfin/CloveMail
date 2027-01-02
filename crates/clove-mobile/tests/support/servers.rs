//! Servers that answer as a test wants them to, and passwords that stay in memory.

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex, atomic::AtomicBool},
};

use clove_core::{
    compose::DraftId,
    mail::{Account, AccountId, AccountSettings, Body, FolderId, MessageKey, Server},
    search::SearchQuery,
};
use clove_flow::servers::Servers;
use clove_store::MailStore;
use clove_sync::{
    ConnectError, EventSender, Events, Fetched, FetchedFiles, FolderEdit, Loaded, LoginError,
    PendingLogin, Proof, Searched, SecretString, SyncEvent, Tokens, Uploading, VaultError,
    WebPicture,
};
use secrecy::ExposeSecret as _;
use tokio::sync::oneshot;

/// The servers of a test.
pub struct Fake {
    database: PathBuf,
    /// What a login is answered with.
    pub answer: Mutex<Result<(), ConnectError>>,
    pub passwords: Mutex<HashMap<String, String>>,
    events: Mutex<Option<Events>>,
    news: EventSender,
}

impl Fake {
    /// Servers for the database in `database`, where fetched texts go.
    pub fn new(database: PathBuf) -> Arc<Self> {
        let (news, events) = clove_sync::events();
        Arc::new(Self {
            database,
            answer: Mutex::new(Ok(())),
            passwords: Mutex::default(),
            events: Mutex::new(Some(events)),
            news,
        })
    }

    pub fn tell(&self, event: SyncEvent) {
        self.news.send(event).expect("the app listens");
    }

    pub fn password_of(&self, user: &str) -> Option<String> {
        self.passwords.lock().expect("no panic").get(user).cloned()
    }
}

fn answered<T>(with: T) -> oneshot::Receiver<T> {
    let (send, answer) = oneshot::channel();
    let _ = send.send(with);
    answer
}

impl Servers for Fake {
    fn check(&self, _: &AccountSettings, _: &Proof) -> Result<(), ConnectError> {
        *self.answer.lock().expect("no panic")
    }

    fn check_sending(
        &self,
        _: &AccountSettings,
        _: &Server,
        _: &Proof,
    ) -> Result<(), ConnectError> {
        Ok(())
    }

    fn save_password(
        &self,
        account: &AccountSettings,
        password: &SecretString,
    ) -> Result<(), VaultError> {
        let mut passwords = self.passwords.lock().expect("no panic");
        passwords.insert(account.user.clone(), password.expose_secret().to_owned());
        Ok(())
    }

    fn password(&self, account: &AccountSettings) -> Result<Option<SecretString>, VaultError> {
        Ok(self.password_of(&account.user).map(Into::into))
    }

    fn delete_secrets(&self, account: &AccountSettings) -> Result<(), VaultError> {
        let mut passwords = self.passwords.lock().expect("no panic");
        passwords.remove(&account.user);
        Ok(())
    }

    fn offers_microsoft(&self) -> bool {
        false
    }

    fn sign_in(&self, _: &str, _: &str, _: bool) -> Result<PendingLogin, LoginError> {
        Err(LoginError::Refused)
    }

    fn save_login(&self, _: &AccountSettings, _: Tokens) -> Result<(), VaultError> {
        Ok(())
    }

    fn proof(&self, account: &AccountSettings) -> Result<Option<Proof>, VaultError> {
        Ok(Some(Proof::Password(
            self.password_of(&account.user)
                .unwrap_or_else(|| "secret".to_owned())
                .into(),
        )))
    }

    fn watch(&self, _: Account, _: Proof) {}

    fn forget(&self, _: AccountId) {}

    fn events(&self) -> Option<Events> {
        self.events.lock().expect("no panic").take()
    }

    fn load(&self, _: AccountId, key: MessageKey) -> Loaded {
        let body = Body {
            text: Some("Fetched just now.".to_owned()),
            ..Body::default()
        };
        let mut store = MailStore::open(&self.database).expect("the database");
        store
            .save_body(key, &body, &[], "Fetched just now.")
            .expect("saved");
        answered(Ok(()))
    }

    fn push(&self, _: AccountId) {}

    fn check_folder(&self, _: AccountId, _: FolderId) -> Loaded {
        answered(Ok(()))
    }

    fn search(&self, _: AccountId, _: SearchQuery, _: Arc<AtomicBool>) -> Searched {
        answered(Ok(Vec::new()))
    }

    fn edit_folder(&self, _: AccountId, _: FolderEdit) -> Loaded {
        answered(Ok(()))
    }

    fn files(&self, _: AccountId, _: MessageKey, parts: Vec<u32>) -> FetchedFiles {
        answered(Ok(parts.iter().map(|_| b"invented".to_vec()).collect()))
    }

    fn whole(&self, _: AccountId, _: MessageKey) -> Fetched {
        answered(Ok(Vec::new()))
    }

    fn held_back(&self) -> usize {
        0
    }

    fn send(&self) {}

    fn upload_draft(&self, _: DraftId) -> Uploading {
        oneshot::channel().1
    }

    fn tidy(&self) {}

    fn pictures(&self, _: &[String]) -> Vec<WebPicture> {
        Vec::new()
    }
}
