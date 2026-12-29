//! Mail addresses: the ones the user types and the ones strangers send from.

use std::fmt;

use thiserror::Error;

use super::clean_name;

/// The longest address mail servers take.
const MAX_ADDRESS: usize = 254;

/// Why a typed address cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum AddressError {
    /// Nothing was typed.
    #[error("no address")]
    Empty,
    /// Not of the shape `name@domain.ending`.
    #[error("not a mail address")]
    Shape,
}

/// An address of the user, checked for its shape.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct EmailAddress(String);

impl EmailAddress {
    /// Reads what was typed. Space around it is forgiven, and the domain is written small.
    ///
    /// # Errors
    ///
    /// If it is empty or does not look like an address.
    pub fn parse(typed: &str) -> Result<Self, AddressError> {
        let typed = typed.trim();
        if typed.is_empty() {
            return Err(AddressError::Empty);
        }
        let (local, domain) = typed.split_once('@').ok_or(AddressError::Shape)?;
        let odd = |c: char| c.is_whitespace() || c.is_control() || "<>(),;:\"[]\\".contains(c);
        let dotted = domain.contains('.') && domain.split('.').all(|part| !part.is_empty());
        if local.is_empty()
            || !dotted
            || domain.contains('@')
            || typed.len() > MAX_ADDRESS
            || typed.contains(odd)
        {
            return Err(AddressError::Shape);
        }
        Ok(Self(format!("{local}@{}", domain.to_lowercase())))
    }

    /// The whole address.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// What follows the `@`.
    #[must_use]
    pub fn domain(&self) -> &str {
        self.0.split_once('@').map_or("", |(_, domain)| domain)
    }
}

impl fmt::Debug for EmailAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EmailAddress(..)")
    }
}

/// A sender or recipient as a mail names it. Both parts are cleaned.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Mailbox {
    name: String,
    address: String,
}

impl Mailbox {
    /// Takes what a mail says. A name that shows another address than the real one is
    /// dropped, since it only serves to pass for someone else.
    #[must_use]
    pub fn new(name: &str, address: &str) -> Self {
        let address = clean_name(address);
        let mut name = clean_name(name);
        let poses = name.contains('@') && !name.eq_ignore_ascii_case(&address);
        if poses || name.eq_ignore_ascii_case(&address) {
            name.clear();
        }
        Self { name, address }
    }

    /// The name, empty if the mail gave none that can be shown.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The address.
    #[must_use]
    pub fn address(&self) -> &str {
        &self.address
    }

    /// What stands in a list: the name, or else the address.
    #[must_use]
    pub fn shown_as(&self) -> &str {
        if self.name.is_empty() {
            &self.address
        } else {
            &self.name
        }
    }
}

impl fmt::Debug for Mailbox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Mailbox(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typed_address_is_trimmed_and_its_domain_written_small() {
        let address = EmailAddress::parse("  Jo.Doe@Example.ORG ").unwrap();

        assert_eq!(address.as_str(), "Jo.Doe@example.org");
        assert_eq!(address.domain(), "example.org");
    }

    #[test]
    fn what_is_no_address_is_refused() {
        assert_eq!(EmailAddress::parse("  "), Err(AddressError::Empty));
        let long = format!("{}@example.org", "a".repeat(250));
        for typed in [
            "jo",
            "@example.org",
            "jo@",
            "jo@localhost",
            "jo@example.",
            "jo@.org",
            "a@b@c.de",
            "jo doe@example.org",
            "<jo@example.org>",
            "jo@example.org\r\nBcc: x@y.de",
            &long,
        ] {
            assert_eq!(
                EmailAddress::parse(typed),
                Err(AddressError::Shape),
                "{typed}"
            );
        }
    }

    #[test]
    fn a_name_that_poses_as_another_address_is_dropped() {
        let sly = Mailbox::new("service@bank.example", "thief@evil.example");
        assert_eq!(sly.shown_as(), "thief@evil.example");

        let same = Mailbox::new("Jo@Example.org", "jo@example.org");
        assert_eq!(same.name(), "");

        let plain = Mailbox::new("  \"Jo Doe\" ", "jo@example.org");
        assert_eq!(plain.shown_as(), "Jo Doe");
        assert_eq!(plain.address(), "jo@example.org");
    }

    #[test]
    fn debug_output_names_nobody() {
        let typed = EmailAddress::parse("jo@example.org").unwrap();
        let sender = Mailbox::new("Jo", "jo@example.org");

        let written = format!("{typed:?} {sender:?}");

        assert!(
            !written.contains("jo") && !written.contains("Jo"),
            "{written}"
        );
    }
}
