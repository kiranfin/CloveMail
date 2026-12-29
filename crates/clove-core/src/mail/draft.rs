//! What is typed about an account, and when it makes one.

use thiserror::Error;

use super::{
    AccountError, AccountSettings, AddressColor, AddressError, AddressSymbol, EmailAddress, Preset,
    Server, Tls, clean_name, preset_for,
};

/// Why what is typed makes no account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum DraftError {
    /// The address.
    #[error(transparent)]
    Address(#[from] AddressError),
    /// An address that takes no password.
    #[error("this address needs the Microsoft login")]
    MicrosoftLogin,
    /// Server, port or user.
    #[error(transparent)]
    Account(#[from] AccountError),
}

/// The fields of an account as they were typed.
#[derive(Clone, Copy)]
pub struct AccountDraft<'a> {
    /// The address.
    pub address: &'a str,
    /// What the side panel shall call it; the address if empty.
    pub name: &'a str,
    /// The server.
    pub host: &'a str,
    /// Its port.
    pub port: &'a str,
    /// How the line is secured.
    pub tls: Tls,
    /// Who logs in.
    pub user: &'a str,
}

impl AccountDraft<'_> {
    /// The account with the mark of `color` and `symbol`.
    ///
    /// # Errors
    ///
    /// Names the first field that cannot be used.
    pub fn settings(
        &self,
        color: AddressColor,
        symbol: AddressSymbol,
    ) -> Result<AccountSettings, DraftError> {
        let address = EmailAddress::parse(self.address)?;
        if preset_for(&address) == Preset::NeedsMicrosoftLogin {
            return Err(DraftError::MicrosoftLogin);
        }
        let port = self.port.trim().parse().map_err(|_| AccountError::Port)?;
        let mut name = clean_name(self.name);
        if name.is_empty() {
            address.as_str().clone_into(&mut name);
        }
        let settings = AccountSettings {
            address,
            name,
            color,
            symbol,
            server: Server {
                host: self.host.trim().to_ascii_lowercase(),
                port,
                tls: self.tls,
            },
            user: self.user.trim().to_owned(),
        };
        settings.check()?;
        Ok(settings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TYPED: AccountDraft<'static> = AccountDraft {
        address: " jo@Example.org ",
        name: "",
        host: " IMAP.example.org ",
        port: "993",
        tls: Tls::Direct,
        user: " jo@example.org ",
    };

    fn made(draft: AccountDraft) -> Result<AccountSettings, DraftError> {
        draft.settings(AddressColor::Moos, AddressSymbol::Club)
    }

    #[test]
    fn what_was_typed_is_trimmed_and_a_missing_name_is_the_address() {
        let account = made(TYPED).unwrap();

        assert_eq!(account.name, "jo@example.org");
        assert_eq!(account.server.host, "imap.example.org");
        assert_eq!(account.user, "jo@example.org");
        assert_eq!(account.symbol, AddressSymbol::Club);
    }

    #[test]
    fn each_field_that_cannot_be_used_is_named() {
        let address = AccountDraft {
            address: "jo",
            ..TYPED
        };
        assert_eq!(made(address), Err(AddressError::Shape.into()));
        let microsoft = AccountDraft {
            address: "jo@outlook.de",
            ..TYPED
        };
        assert_eq!(made(microsoft), Err(DraftError::MicrosoftLogin));
        for port in ["", "imap", "0", "70000"] {
            let wrong = AccountDraft { port, ..TYPED };
            assert_eq!(made(wrong), Err(AccountError::Port.into()), "{port}");
        }
        let user = AccountDraft { user: "", ..TYPED };
        assert_eq!(made(user), Err(AccountError::User.into()));
    }
}
