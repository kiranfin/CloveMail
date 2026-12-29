//! Mail servers and a password store that exist only inside the test.

use std::{collections::HashMap, sync::Mutex};

use clove_app::services::Servers;
use clove_core::mail::{Account, AccountId, AccountSettings};
use clove_sync::{
    ConnectError, EventSender, Events, SecretString, SyncEvent, SyncState, VaultError,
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

#[derive(Default)]
pub struct FakeServers {
    /// Why the next logins fail, if they shall.
    pub refuses: Mutex<Option<ConnectError>>,
    pub asked: Mutex<Vec<Asked>>,
    /// Saved passwords by user and host.
    pub passwords: Mutex<HashMap<String, String>>,
    /// Each time an account was to be watched, with the password it got.
    pub watched: Mutex<Vec<(i64, String)>>,
    pub forgotten: Mutex<Vec<AccountId>>,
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
    fn check(
        &self,
        account: &AccountSettings,
        password: &SecretString,
    ) -> Result<(), ConnectError> {
        self.asked.lock().unwrap().push(Asked {
            user: account.user.clone(),
            host: account.server.host.clone(),
            port: account.server.port,
            password: password.expose_secret().to_owned(),
        });
        match *self.refuses.lock().unwrap() {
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

    fn delete_password(&self, account: &AccountSettings) -> Result<(), VaultError> {
        self.passwords.lock().unwrap().remove(&login(account));
        Ok(())
    }

    fn watch(&self, account: Account, password: SecretString) {
        let secret = password.expose_secret().to_owned();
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
}
