//! Passwords in the Windows Credential Manager, the only place they are ever kept.

use clove_core::mail::AccountSettings;
use keyring::{Entry, Error};
use secrecy::{ExposeSecret, SecretString};

use crate::VaultError;

/// The passwords of one program.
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
        let entry = self.entry(account)?;
        entry.set_password(password.expose_secret()).map_err(failed)
    }

    /// The password of an account, `None` if none is saved.
    ///
    /// # Errors
    ///
    /// If Windows cannot read it.
    pub fn load(&self, account: &AccountSettings) -> Result<Option<SecretString>, VaultError> {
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
        match self.entry(account)?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(error) => Err(failed(error)),
        }
    }

    /// The entry of an account. It goes by who logs in where, not by the number in the
    /// database: a second data folder counts from one again.
    fn entry(&self, account: &AccountSettings) -> Result<Entry, VaultError> {
        let login = format!("{} at {}", account.user, account.server.host);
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
    use clove_core::mail::{AddressColor, AddressSymbol, EmailAddress, Server, Tls};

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
        }
    }

    fn password(vault: &Vault, account: &AccountSettings) -> Option<String> {
        let found = vault.load(account).unwrap();
        found.map(|secret| secret.expose_secret().to_owned())
    }

    /// Against the real Credential Manager, with made up entries that are removed again.
    #[test]
    fn a_password_is_saved_replaced_and_removed_for_its_account_only() {
        let vault = Vault::named(&format!("CloveMail-test-{}", std::process::id()));
        let (jo, max) = (account("jo@example.org"), account("max@example.org"));
        assert_eq!(password(&vault, &jo), None);

        vault.save(&jo, &"first".into()).unwrap();
        vault.save(&jo, &"pässword \"2\"".into()).unwrap();
        let saved = password(&vault, &jo);
        let other = password(&vault, &max);
        vault.delete(&jo).unwrap();

        assert_eq!(saved.as_deref(), Some("pässword \"2\""));
        assert_eq!(other, None);
        assert_eq!(password(&vault, &jo), None);
        assert_eq!(vault.delete(&jo), Ok(()));
    }
}
