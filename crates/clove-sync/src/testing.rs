//! What the tests of the sync share: a database of their own, a connector that trusts the test
//! certificate and the account of the fake server.

use std::{
    fs,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use clove_core::mail::{
    AccountSettings, AddressColor, AddressSymbol, EmailAddress, Server, SignIn, Tls,
};
use clove_store::MailStore;
use rustls::RootCertStore;

use crate::{Connector, Proof, TokenKeeper, connect, fake_server};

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
