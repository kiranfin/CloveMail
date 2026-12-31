//! What an account needs to write mails, besides what it needs to read them.

use std::fmt;

use super::{AddressError, EmailAddress, Server};

/// The sender side of an account.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct SendSettings {
    /// The name shown beside the sender address, empty for none.
    pub sender_name: String,
    /// What goes below every mail, empty for nothing.
    pub signature: String,
    /// Other addresses of an own domain that arrive here and can send.
    pub aliases: Vec<EmailAddress>,
    /// Where mails are handed over, `None` if none was saved.
    pub server: Option<Server>,
}

impl fmt::Debug for SendSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SendSettings(..)")
    }
}

/// The aliases typed into one field, apart by commas, semicolons or spaces. `own` is the
/// address of the account, which is not an alias of itself, and none stands twice.
///
/// # Errors
///
/// If one of them is no address.
pub fn parse_aliases(typed: &str, own: &EmailAddress) -> Result<Vec<EmailAddress>, AddressError> {
    let mut aliases: Vec<EmailAddress> = Vec::new();
    let parts = typed.split(|c: char| matches!(c, ',' | ';') || c.is_whitespace());
    for part in parts.filter(|part| !part.is_empty()) {
        let alias = EmailAddress::parse(part)?;
        let known = aliases.iter().chain([own]);
        let twice = known
            .into_iter()
            .any(|one| one.as_str().eq_ignore_ascii_case(alias.as_str()));
        if !twice {
            aliases.push(alias);
        }
    }
    Ok(aliases)
}

/// By which way an account hands its mails over.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SendWay {
    /// Its server for sending.
    #[default]
    Smtp,
    /// Microsoft Graph, for a Microsoft account whose server for sending refuses the login.
    Graph,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aliases_are_read_once_each_and_the_own_address_is_none() {
        let own = EmailAddress::parse("jo@example.org").unwrap();
        let typed = "info@example.org; Info@example.org,\nJO@example.org shop@example.org";

        let read = parse_aliases(typed, &own).unwrap();

        let read: Vec<&str> = read.iter().map(EmailAddress::as_str).collect();
        assert_eq!(read, ["info@example.org", "shop@example.org"]);
        assert_eq!(parse_aliases("info", &own), Err(AddressError::Shape));
        assert_eq!(parse_aliases(" ", &own), Ok(Vec::new()));
    }
}
