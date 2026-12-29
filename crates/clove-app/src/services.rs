//! What the app reaches outside its window: the mail servers and the Credential Manager. A
//! test puts its own in their place, so that it never touches a real one.

use std::{path::PathBuf, sync::Arc};

use clove_core::mail::AccountSettings;
use clove_sync::{ConnectError, Connector, SecretString, Vault, VaultError};

/// Mail servers and saved passwords.
pub trait Servers: Send + Sync {
    /// Logs in and out again. May take long, so it is not for the window thread.
    ///
    /// # Errors
    ///
    /// Says why there is no login.
    fn check(&self, account: &AccountSettings, password: &SecretString)
    -> Result<(), ConnectError>;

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
}

/// The real servers and the Windows Credential Manager.
pub struct Live {
    vault: Vault,
}

impl Live {
    /// Keeps passwords under `service`.
    #[must_use]
    pub fn new(service: &str) -> Self {
        Self {
            vault: Vault::named(service),
        }
    }
}

impl Servers for Live {
    fn check(
        &self,
        account: &AccountSettings,
        password: &SecretString,
    ) -> Result<(), ConnectError> {
        Connector::new()?.check(account, password)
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
}

/// What a window of the app works with besides its settings.
pub struct Services {
    /// The file of the mail database.
    pub database: PathBuf,
    /// Servers and passwords.
    pub servers: Arc<dyn Servers>,
}
