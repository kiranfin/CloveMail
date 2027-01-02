//! Passwords and the tokens of logins in the Windows Credential Manager, on the phone
//! encrypted with a key of the Android Keystore. Nowhere else are they ever kept.

mod tokens;

use std::sync::{Mutex, MutexGuard, PoisonError};

use clove_core::mail::AccountSettings;
#[cfg(not(target_os = "android"))]
use keyring::{Entry, Error};
#[cfg(target_os = "android")]
use keyring_core::{Entry, Error};
use secrecy::{ExposeSecret, SecretString};

use crate::VaultError;

/// The Credential Manager loses writes that happen at the same time, and connections of
/// several accounts save their tokens whenever they like.
fn one_at_a_time() -> MutexGuard<'static, ()> {
    static BUSY: Mutex<()> = Mutex::new(());
    // It guards no data of ours, so a panic elsewhere leaves nothing broken.
    BUSY.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Has every [`Vault`] keep its secrets with the Android Keystore. Once, before the first.
///
/// # Errors
///
/// If Android does not give a place to keep them.
#[cfg(target_os = "android")]
pub fn use_android_keystore() -> Result<(), VaultError> {
    let store = android_native_keyring_store::Store::new().map_err(failed)?;
    keyring_core::set_default_store(store);
    Ok(())
}

/// The secrets of one program.
#[derive(Clone)]
pub struct Vault {
    service: String,
}

impl Default for Vault {
    fn default() -> Self {
        Self::named("CloveMail")
    }
}

impl Vault {
    /// Keeps passwords under a name of its own, so that a test or a development run cannot
    /// touch the passwords of the installed app.
    #[must_use]
    pub fn named(service: &str) -> Self {
        Self {
            service: service.to_owned(),
        }
    }

    /// Saves the password of an account, over an older one.
    ///
    /// # Errors
    ///
    /// If Windows cannot save it.
    pub fn save(
        &self,
        account: &AccountSettings,
        password: &SecretString,
    ) -> Result<(), VaultError> {
        let _turn = one_at_a_time();
        let entry = self.entry(account)?;
        entry.set_password(password.expose_secret()).map_err(failed)
    }

    /// The password of an account, `None` if none is saved.
    ///
    /// # Errors
    ///
    /// If Windows cannot read it.
    pub fn load(&self, account: &AccountSettings) -> Result<Option<SecretString>, VaultError> {
        let _turn = one_at_a_time();
        match self.entry(account)?.get_password() {
            Ok(password) => Ok(Some(password.into())),
            Err(Error::NoEntry) => Ok(None),
            Err(error) => Err(failed(error)),
        }
    }

    /// Removes the password of an account. Having none is fine.
    ///
    /// # Errors
    ///
    /// If Windows cannot remove it.
    pub fn delete(&self, account: &AccountSettings) -> Result<(), VaultError> {
        let _turn = one_at_a_time();
        match self.entry(account)?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(error) => Err(failed(error)),
        }
    }

    /// The entry of an account. It goes by who logs in where, not by the number in the
    /// database: a second data folder counts from one again.
    fn entry(&self, account: &AccountSettings) -> Result<Entry, VaultError> {
        self.named_entry(account, "")
    }

    fn named_entry(&self, account: &AccountSettings, what: &str) -> Result<Entry, VaultError> {
        let login = format!("{} at {}{what}", account.user, account.server.host);
        Entry::new(&self.service, &login).map_err(failed)
    }
}

// Taken by value to fit `map_err`, and so that whatever secret it holds ends here.
#[allow(clippy::needless_pass_by_value)]
fn failed(error: Error) -> VaultError {
    // The text of these errors never holds the secret, their debug output can.
    tracing::warn!(%error, "Credential Manager");
    VaultError
}

#[cfg(test)]
mod tests {
    use clove_core::mail::{AddressColor, AddressSymbol, EmailAddress, Server, SignIn, Tls};

    use super::*;

    fn account(user: &str) -> AccountSettings {
        AccountSettings {
            address: EmailAddress::parse("jo@example.org").unwrap(),
            name: "Test".to_owned(),
            color: AddressColor::Blau,
            symbol: AddressSymbol::Home,
            server: Server {
                host: "imap.example.org".to_owned(),
                port: 993,
                tls: Tls::Direct,
            },
            user: user.to_owned(),
            sign_in: SignIn::Password,
        }
    }

    fn password(vault: &Vault, account: &AccountSettings) -> Option<String> {
        let found = vault.load(account).unwrap();
        found.map(|secret| secret.expose_secret().to_owned())
    }

    /// Removes the password even if the test fails.
    struct Cleanup<'a>(&'a Vault, &'a AccountSettings);

    impl Drop for Cleanup<'_> {
        fn drop(&mut self) {
            let _ = self.0.delete(self.1);
        }
    }

    /// Against the real Credential Manager, with made up entries that are removed again.
    #[test]
    fn a_password_is_saved_replaced_and_removed_for_its_account_only() {
        let vault = Vault::named(&format!("CloveMail-test-{}", std::process::id()));
        let (jo, max) = (account("jo@example.org"), account("max@example.org"));
        assert_eq!(password(&vault, &jo), None);

        let cleanup = Cleanup(&vault, &jo);
        vault.save(&jo, &"first".into()).unwrap();
        vault.save(&jo, &"pässword \"2\"".into()).unwrap();
        let saved = password(&vault, &jo);
        let other = password(&vault, &max);
        drop(cleanup);

        assert_eq!(saved.as_deref(), Some("pässword \"2\""));
        assert_eq!(other, None);
        assert_eq!(password(&vault, &jo), None);
        assert_eq!(vault.delete(&jo), Ok(()));
    }
}
