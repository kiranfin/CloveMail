//! Mail servers and a password store that exist only inside the test.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, atomic::AtomicBool},
};

use clove_app::services::Servers;
use clove_core::{
    compose::DraftId,
    mail::{Account, AccountId, AccountSettings, FolderId, MessageKey, Server, SignIn},
    search::SearchQuery,
};
use clove_sync::{
    ConnectError, DraftUpload, EventSender, Events, Fetched, FetchedFiles, FolderEdit, Loaded,
    LoginError, PendingLogin, Proof, Searched, SecretString, SyncError, SyncEvent, SyncState,
    Tokens, Uploading, VaultError, WebPicture,
};
use secrecy::ExposeSecret;

/// What a server was asked: who, where and with which password.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    pub user: String,
    pub host: String,
    pub port: u16,
    pub password: String,
}

type Delivery = Box<dyn Fn(MessageKey) + Send>;

type CheckAnswer = tokio::sync::oneshot::Sender<Result<(), SyncError>>;

type LoginAnswer = tokio::sync::oneshot::Sender<Result<Tokens, LoginError>>;

/// What a server got to log in with, as text: a password, or `token <access token>`.
fn shown(proof: &Proof) -> String {
    match proof {
        Proof::Password(password) => password.expose_secret().to_owned(),
        Proof::Token(token) => format!("token {}", token.expose_secret()),
        Proof::Login(_) => "saved login".to_owned(),
    }
}

#[derive(Default)]
pub struct FakeServers {
    /// Why the next logins fail, if they shall.
    pub refuses: Mutex<Option<ConnectError>>,
    pub asked: Mutex<Vec<Asked>>,
    /// The same for the server for sending, and why that login fails, if it shall.
    pub asked_sending: Mutex<Vec<Asked>>,
    pub refuses_sending: Mutex<Option<ConnectError>>,
    /// Saved passwords by user and host.
    pub passwords: Mutex<HashMap<String, String>>,
    /// Each time an account was to be watched, with the password it got.
    pub watched: Mutex<Vec<(i64, String)>>,
    pub forgotten: Mutex<Vec<AccountId>>,
    /// Each mail whose content was asked for, with its account.
    pub loads: Mutex<Vec<(i64, i64)>>,
    /// Why that fails, if it shall.
    pub load_fails: Mutex<Option<SyncError>>,
    /// What puts the content into the database, as the sync would.
    pub delivers: Mutex<Option<Delivery>>,
    /// Each folder that was to be looked at, by account and folder.
    pub checked: Mutex<Vec<(i64, i64)>>,
    /// Why that fails, if it shall.
    pub check_fails: Mutex<Option<SyncError>>,
    /// Whether the answer is kept back, in `held_check`.
    pub hold_check: Mutex<bool>,
    pub held_check: Mutex<Option<CheckAnswer>>,
    /// What was asked to be done with folders, and why it fails, if it shall.
    pub edits: Mutex<Vec<(i64, FolderEdit)>>,
    pub edit_fails: Mutex<Option<SyncError>>,
    /// Each time an account was told that changes wait.
    pub pushed: Mutex<Vec<i64>>,
    /// Each file that was asked for, by mail and part.
    pub files_asked: Mutex<Vec<(i64, u32)>>,
    /// Why fetching a file or a mail fails, if it shall. Every file holds "content".
    pub file_fails: Mutex<Option<SyncError>>,
    /// Each mail that was asked for as it is, and what the server has of it.
    pub whole_asked: Mutex<Vec<i64>>,
    pub mail: Mutex<Vec<u8>>,
    /// Each time pictures were asked for, with their addresses.
    pub pictures_asked: Mutex<Vec<Vec<String>>>,
    /// Each draft whose server copy was asked for.
    pub uploads: Mutex<Vec<i64>>,
    /// How an upload goes, `None` for well.
    pub upload_outcome: Mutex<Option<Result<DraftUpload, SyncError>>>,
    /// How often the outbox was said to have something to send.
    pub sends: Mutex<usize>,
    /// How many mails the sync says it held back at the start.
    pub held_back: Mutex<usize>,
    /// How often server copies were said to wait for removal.
    pub tidied: Mutex<usize>,
    /// The build has no Microsoft login.
    pub no_microsoft: Mutex<bool>,
    /// Each address a login was started for.
    pub sign_ins: Mutex<Vec<String>>,
    /// Whether each of them asked to send through Graph.
    pub asked_graph: Mutex<Vec<bool>>,
    /// The end of the last login that was started, for the test to send.
    pub browser: Mutex<Option<LoginAnswer>>,
    /// Saved logins by user and host: the refresh token of each.
    pub logins: Mutex<HashMap<String, String>>,
    /// Each account whose server was asked to search.
    pub searched: Mutex<Vec<i64>>,
    /// What it finds, or why it fails.
    pub server_finds: Mutex<Vec<MessageKey>>,
    pub search_fails: Mutex<Option<SyncError>>,
    /// Where the window that runs listens.
    news: Mutex<Option<EventSender>>,
}

fn login(account: &AccountSettings) -> String {
    format!("{} at {}", account.user, account.server.host)
}

impl FakeServers {
    /// Sends news as the sync would.
    pub fn tell(&self, account: i64, state: SyncState) {
        let news = self.news.lock().unwrap();
        let event = SyncEvent {
            account: AccountId(account),
            state,
        };
        news.as_ref().unwrap().send(event).unwrap();
    }
}

impl Servers for FakeServers {
    fn check(&self, account: &AccountSettings, proof: &Proof) -> Result<(), ConnectError> {
        self.asked.lock().unwrap().push(Asked {
            user: account.user.clone(),
            host: account.server.host.clone(),
            port: account.server.port,
            password: shown(proof),
        });
        match *self.refuses.lock().unwrap() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn check_sending(
        &self,
        account: &AccountSettings,
        server: &Server,
        proof: &Proof,
    ) -> Result<(), ConnectError> {
        self.asked_sending.lock().unwrap().push(Asked {
            user: account.user.clone(),
            host: server.host.clone(),
            port: server.port,
            password: shown(proof),
        });
        match *self.refuses_sending.lock().unwrap() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn save_password(
        &self,
        account: &AccountSettings,
        password: &SecretString,
    ) -> Result<(), VaultError> {
        let secret = password.expose_secret().to_owned();
        self.passwords
            .lock()
            .unwrap()
            .insert(login(account), secret);
        Ok(())
    }

    fn password(&self, account: &AccountSettings) -> Result<Option<SecretString>, VaultError> {
        let saved = self.passwords.lock().unwrap().get(&login(account)).cloned();
        Ok(saved.map(SecretString::from))
    }

    fn delete_secrets(&self, account: &AccountSettings) -> Result<(), VaultError> {
        self.passwords.lock().unwrap().remove(&login(account));
        self.logins.lock().unwrap().remove(&login(account));
        Ok(())
    }

    fn offers_microsoft(&self) -> bool {
        !*self.no_microsoft.lock().unwrap()
    }

    fn sign_in(&self, address: &str, _: &str, graph: bool) -> Result<PendingLogin, LoginError> {
        self.sign_ins.lock().unwrap().push(address.to_owned());
        self.asked_graph.lock().unwrap().push(graph);
        let (pending, answer) = PendingLogin::new("https://login.example/".to_owned());
        *self.browser.lock().unwrap() = Some(answer);
        Ok(pending)
    }

    fn save_login(&self, account: &AccountSettings, _: Tokens) -> Result<(), VaultError> {
        let mut logins = self.logins.lock().unwrap();
        logins.insert(login(account), "refresh".to_owned());
        Ok(())
    }

    fn proof(&self, account: &AccountSettings) -> Result<Option<Proof>, VaultError> {
        if account.sign_in == SignIn::Password {
            return Ok(self.password(account)?.map(Proof::from));
        }
        let saved = self.logins.lock().unwrap().contains_key(&login(account));
        Ok(saved.then(|| Proof::Token("saved".into())))
    }

    fn watch(&self, account: Account, proof: Proof) {
        let secret = shown(&proof);
        self.watched.lock().unwrap().push((account.id.0, secret));
    }

    fn forget(&self, account: AccountId) {
        self.forgotten.lock().unwrap().push(account);
    }

    fn events(&self) -> Option<Events> {
        let (sender, events) = clove_sync::events();
        *self.news.lock().unwrap() = Some(sender);
        Some(events)
    }

    fn load(&self, account: AccountId, key: MessageKey) -> Loaded {
        self.loads.lock().unwrap().push((account.0, key.0));
        let (done, answer) = tokio::sync::oneshot::channel();
        let outcome = *self.load_fails.lock().unwrap();
        if outcome.is_none()
            && let Some(deliver) = self.delivers.lock().unwrap().as_ref()
        {
            deliver(key);
        }
        done.send(outcome.map_or(Ok(()), Err)).unwrap();
        answer
    }

    fn push(&self, account: AccountId) {
        self.pushed.lock().unwrap().push(account.0);
    }

    fn check_folder(&self, account: AccountId, folder: FolderId) -> Loaded {
        self.checked.lock().unwrap().push((account.0, folder.0));
        let (done, answer) = tokio::sync::oneshot::channel();
        if *self.hold_check.lock().unwrap() {
            *self.held_check.lock().unwrap() = Some(done);
        } else {
            let outcome = *self.check_fails.lock().unwrap();
            // Nobody waits after a change.
            let _ = done.send(outcome.map_or(Ok(()), Err));
        }
        answer
    }

    fn search(&self, account: AccountId, _: SearchQuery, _: Arc<AtomicBool>) -> Searched {
        self.searched.lock().unwrap().push(account.0);
        let (done, answer) = tokio::sync::oneshot::channel();
        let found = match *self.search_fails.lock().unwrap() {
            Some(error) => Err(error),
            None => Ok(self.server_finds.lock().unwrap().clone()),
        };
        done.send(found).unwrap();
        answer
    }

    fn edit_folder(&self, account: AccountId, edit: FolderEdit) -> Loaded {
        self.edits.lock().unwrap().push((account.0, edit));
        let (done, answer) = tokio::sync::oneshot::channel();
        let outcome = *self.edit_fails.lock().unwrap();
        done.send(outcome.map_or(Ok(()), Err)).unwrap();
        answer
    }

    fn files(&self, _: AccountId, key: MessageKey, parts: Vec<u32>) -> FetchedFiles {
        let mut asked = self.files_asked.lock().unwrap();
        asked.extend(parts.iter().map(|part| (key.0, *part)));
        let (done, answer) = tokio::sync::oneshot::channel();
        let outcome = *self.file_fails.lock().unwrap();
        let content = || Ok(vec![b"content".to_vec(); parts.len()]);
        done.send(outcome.map_or_else(content, Err)).unwrap();
        answer
    }

    fn whole(&self, _: AccountId, key: MessageKey) -> Fetched {
        self.whole_asked.lock().unwrap().push(key.0);
        let (done, answer) = tokio::sync::oneshot::channel();
        let outcome = *self.file_fails.lock().unwrap();
        let mail = self.mail.lock().unwrap().clone();
        done.send(outcome.map_or(Ok(mail), Err)).unwrap();
        answer
    }

    fn held_back(&self) -> usize {
        *self.held_back.lock().unwrap()
    }

    fn send(&self) {
        *self.sends.lock().unwrap() += 1;
    }

    fn upload_draft(&self, draft: DraftId) -> Uploading {
        self.uploads.lock().unwrap().push(draft.0);
        let (done, answer) = tokio::sync::oneshot::channel();
        let outcome = *self.upload_outcome.lock().unwrap();
        done.send(outcome.unwrap_or(Ok(DraftUpload::Saved)))
            .unwrap();
        answer
    }

    fn tidy(&self) {
        *self.tidied.lock().unwrap() += 1;
    }

    fn pictures(&self, addresses: &[String]) -> Vec<WebPicture> {
        self.pictures_asked.lock().unwrap().push(addresses.to_vec());
        // The header of a PNG of one pixel is enough to be taken for a picture.
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        png.extend([0, 0, 0, 1, 0, 0, 0, 1]);
        let all = addresses.iter();
        all.map(|address| (address.clone(), png.clone())).collect()
    }
}
