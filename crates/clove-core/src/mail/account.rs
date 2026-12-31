//! An address the user added, and how to reach its mails.

use std::fmt;

use thiserror::Error;

use super::EmailAddress;

/// Which account, stable for as long as it exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AccountId(pub i64);

/// The mark of an address in lists, in the order the themes hold their colors.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AddressColor {
    /// Blue.
    #[default]
    Blau,
    /// Teal.
    Petrol,
    /// Green.
    Moos,
    /// Purple.
    Pflaume,
    /// Coral.
    Koralle,
    /// Ochre.
    Ocker,
    /// Gray.
    Grau,
}

impl AddressColor {
    /// All colors, in the order of the themes.
    pub const ALL: [Self; 7] = [
        Self::Blau,
        Self::Petrol,
        Self::Moos,
        Self::Pflaume,
        Self::Koralle,
        Self::Ocker,
        Self::Grau,
    ];

    /// The color for a new address: the first that is not used yet, and once all are, the one
    /// used least.
    #[must_use]
    pub fn next_free(used: &[Self]) -> Self {
        let times = |color: &Self| used.iter().filter(|&c| c == color).count();
        Self::ALL.into_iter().min_by_key(times).unwrap_or_default()
    }
}

/// The sign of an address, which tells addresses apart also without their colors.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AddressSymbol {
    /// A house, for private mail.
    #[default]
    Home,
    /// A graduation cap, for studies.
    Study,
    /// Brackets, for projects.
    Code,
    /// A suitcase, for work.
    Work,
    /// A leaf, for a club.
    Club,
    /// A star.
    Star,
    /// A folder, for the old and the rest.
    Folder,
}

impl AddressSymbol {
    /// All symbols, in the order they are offered and stored.
    pub const ALL: [Self; 7] = [
        Self::Home,
        Self::Study,
        Self::Code,
        Self::Work,
        Self::Club,
        Self::Star,
        Self::Folder,
    ];
}

/// How the line to a server is secured. There is no way without.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tls {
    /// Secured from the first byte.
    #[default]
    Direct,
    /// Secured by `STARTTLS` before anything is said.
    StartTls,
}

impl Tls {
    /// The usual port for sending.
    #[must_use]
    pub const fn smtp_port(self) -> u16 {
        match self {
            Self::Direct => 465,
            Self::StartTls => 587,
        }
    }

    /// The usual port of IMAP.
    #[must_use]
    pub const fn imap_port(self) -> u16 {
        match self {
            Self::Direct => 993,
            Self::StartTls => 143,
        }
    }
}

/// Where a mail server is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Server {
    /// Its name.
    pub host: String,
    /// Its port.
    pub port: u16,
    /// How the line is secured.
    pub tls: Tls,
}

impl Server {
    /// Whether it can be connected to.
    ///
    /// # Errors
    ///
    /// Names what cannot be used.
    pub fn check(&self) -> Result<(), AccountError> {
        let fits = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-');
        if self.host.is_empty() || !self.host.chars().all(fits) {
            return Err(AccountError::Host);
        }
        if self.port == 0 {
            return Err(AccountError::Port);
        }
        Ok(())
    }
}

/// Why an account cannot be saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum AccountError {
    /// The server is missing or is not a host name.
    #[error("not a server name")]
    Host,
    /// Port zero.
    #[error("not a port")]
    Port,
    /// Nobody to log in as.
    #[error("no user name")]
    User,
}

/// How an account proves who it is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SignIn {
    /// With a password or app password.
    #[default]
    Password,
    /// With the Microsoft login in the browser.
    Microsoft,
}

/// What the user decides about an account. The password is not part of it: it lives in the
/// Credential Manager only.
#[derive(Clone, PartialEq, Eq)]
pub struct AccountSettings {
    /// The address.
    pub address: EmailAddress,
    /// What the side panel calls it.
    pub name: String,
    /// The color of its mark.
    pub color: AddressColor,
    /// The sign of its mark.
    pub symbol: AddressSymbol,
    /// Where the mails come from.
    pub server: Server,
    /// Who logs in there.
    pub user: String,
    /// What it logs in with.
    pub sign_in: SignIn,
}

impl AccountSettings {
    /// Whether both log in as the same user at the same server, and so share a password.
    #[must_use]
    pub fn shares_login(&self, other: &Self) -> bool {
        self.user == other.user && self.server.host.eq_ignore_ascii_case(&other.server.host)
    }

    /// Whether this can be used to connect.
    ///
    /// # Errors
    ///
    /// Names the first field that cannot.
    pub fn check(&self) -> Result<(), AccountError> {
        self.server.check()?;
        if self.user.trim().is_empty() || self.user.chars().any(char::is_control) {
            return Err(AccountError::User);
        }
        Ok(())
    }
}

impl fmt::Debug for AccountSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AccountSettings(..)")
    }
}

/// A saved account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// Which one.
    pub id: AccountId,
    /// What the user decided about it.
    pub settings: AccountSettings,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> AccountSettings {
        AccountSettings {
            address: EmailAddress::parse("jo@example.org").unwrap(),
            name: "Private".to_owned(),
            color: AddressColor::Blau,
            symbol: AddressSymbol::Home,
            server: Server {
                host: "imap.example.org".to_owned(),
                port: 993,
                tls: Tls::Direct,
            },
            user: "jo@example.org".to_owned(),
            sign_in: SignIn::Password,
        }
    }

    #[test]
    fn each_field_that_cannot_connect_is_named() {
        assert_eq!(settings().check(), Ok(()));
        for host in ["", "imap example", "imaps://example.org", "a/b"] {
            let mut wrong = settings();
            wrong.server.host = host.to_owned();
            assert_eq!(wrong.check(), Err(AccountError::Host), "{host}");
        }
        let mut wrong = settings();
        wrong.server.port = 0;
        assert_eq!(wrong.check(), Err(AccountError::Port));
        let mut wrong = settings();
        wrong.user = " ".to_owned();
        assert_eq!(wrong.check(), Err(AccountError::User));
        wrong.user = "jo\r\nLOGOUT".to_owned();
        assert_eq!(wrong.check(), Err(AccountError::User));
    }

    #[test]
    fn a_new_address_gets_a_color_of_its_own_while_there_is_one() {
        use AddressColor::{Blau, Moos, Petrol};

        assert_eq!(AddressColor::next_free(&[]), Blau);
        assert_eq!(AddressColor::next_free(&[Blau, Moos]), Petrol);
        let mut all = AddressColor::ALL.to_vec();
        all.push(Blau);
        assert_eq!(AddressColor::next_free(&all), Petrol);
    }

    #[test]
    fn the_usual_port_follows_from_the_security() {
        assert_eq!(Tls::Direct.imap_port(), 993);
        assert_eq!(Tls::StartTls.imap_port(), 143);
        assert_eq!(Tls::Direct.smtp_port(), 465);
        assert_eq!(Tls::StartTls.smtp_port(), 587);
    }

    #[test]
    fn debug_output_names_nobody() {
        assert!(!format!("{:?}", settings()).contains("example"));
    }
}
