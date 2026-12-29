//! Mail servers and a password store that exist only inside the test.

use std::{collections::HashMap, sync::Mutex};

use clove_app::services::Servers;
use clove_core::mail::AccountSettings;
use clove_sync::{ConnectError, SecretString, VaultError};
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
}

fn login(account: &AccountSettings) -> String {
    format!("{} at {}", account.user, account.server.host)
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
}
