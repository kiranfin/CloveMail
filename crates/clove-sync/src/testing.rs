//! What the tests of the sync share: a database of their own, a connector that trusts the test
//! certificate and the account of the fake server.

use std::{
    fs,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use clove_core::mail::{
    Account, AccountSettings, AddressColor, AddressSymbol, EmailAddress, MessageKey, Server,
    SignIn, Tls,
};
use clove_store::{Folder, MailStore};
use rustls::RootCertStore;

use crate::{
    Connector, Proof, Session, TokenKeeper, connect,
    fake_server::{self, Inbox, Mood, PASSWORD},
    pass::{Look, look},
    sweep,
};

/// A folder below the system temp folder, removed when dropped.
pub(crate) struct Scratch(PathBuf);

impl Scratch {
    pub(crate) fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("clove-sync-{}-{number}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }

    pub(crate) fn database(&self) -> PathBuf {
        self.0.join("mail.db")
    }

    pub(crate) fn store(&self) -> MailStore {
        MailStore::open(&self.database()).unwrap()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Trusts the test root and nothing else.
pub(crate) fn connector(patience: Duration) -> Connector {
    let mut roots = RootCertStore::empty();
    roots.add(fake_server::test_root()).unwrap();
    let config = connect::builder()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let mut connector = Connector::with(config, patience);
    connector.extra_root = Some(fake_server::test_root());
    connector
}

pub(crate) fn account(port: u16, tls: Tls) -> AccountSettings {
    AccountSettings {
        address: EmailAddress::parse("jo@example.org").unwrap(),
        name: "Test".to_owned(),
        color: AddressColor::Blau,
        symbol: AddressSymbol::Home,
        server: Server {
            host: "127.0.0.1".to_owned(),
            port,
            tls,
        },
        user: "jo@example.org".to_owned(),
        sign_in: SignIn::Password,
    }
}

/// A login through the browser with this access token.
pub(crate) fn login(token: &str) -> Proof {
    let account = account(993, Tls::Direct);
    Proof::Login(Arc::new(TokenKeeper::holding(token, account)))
}

/// A fake server, a database that knows its account, and a logged in connection.
pub(crate) struct Served {
    pub(crate) inbox: Arc<Mutex<Inbox>>,
    pub(crate) store: MailStore,
    pub(crate) account: Account,
    pub(crate) session: Session,
    port: u16,
    _scratch: Scratch,
}

impl Served {
    /// The server with `mails` in its inbox and these folders, changed by `set` before
    /// anything connects.
    pub(crate) async fn new(folders: &[&str], set: impl FnOnce(&mut Inbox)) -> Self {
        let inbox = Inbox::shared();
        {
            let mut server = inbox.lock().unwrap();
            server.folders = folders.iter().map(|&name| ("", name.to_owned())).collect();
            set(&mut server);
        }
        let (port, _) = fake_server::start_with(Mood::Direct, Arc::clone(&inbox)).await;
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let settings = account(port, Tls::Direct);
        let id = store.add_account(&settings).unwrap();
        let session = connector(Duration::from_secs(20))
            .connect(&settings, &PASSWORD.into())
            .await
            .unwrap();
        Self {
            inbox,
            store,
            account: Account { id, settings },
            session,
            port,
            _scratch: scratch,
        }
    }

    /// Connects anew, after a connection that was lost.
    pub(crate) async fn reconnect(&mut self) {
        let settings = account(self.port, Tls::Direct);
        self.session = connector(Duration::from_secs(20))
            .connect(&settings, &PASSWORD.into())
            .await
            .unwrap();
    }

    /// Takes over the server's folders.
    pub(crate) async fn list(&mut self) {
        sweep::take_list(&mut self.session, &mut self.store, self.account.id)
            .await
            .unwrap();
    }

    pub(crate) fn folder(&self, name: &str) -> Option<Folder> {
        let folders = self.store.folders(self.account.id).unwrap();
        folders.into_iter().find(|folder| folder.name == name)
    }

    /// Looks at one folder.
    pub(crate) async fn look(&mut self, name: &str) -> Look {
        let folder = self.folder(name).unwrap();
        look(
            &mut self.session,
            &mut self.store,
            &folder,
            0,
            &mut |_, _| {},
        )
        .await
        .unwrap()
    }

    /// The only mail of a folder as the store has it.
    pub(crate) fn only(&self, name: &str) -> (MessageKey, u32) {
        let folder = self.folder(name).unwrap().id;
        let mails = self.store.folder_mails(folder).unwrap();
        assert_eq!(mails.len(), 1, "{name}");
        let mail = self.store.message(mails[0].key).unwrap().unwrap();
        (mail.key, mail.uid)
    }
}
