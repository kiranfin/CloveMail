//! What the user types or pastes into a recipient field.

use crate::mail::{AddressError, EmailAddress, Mailbox};

/// Cuts a pasted list at commas, semicolons and line ends, but not inside quotes or angle
/// brackets, where a name like `"Doe, Jo"` has its own comma.
#[must_use]
pub fn split_recipients(typed: &str) -> Vec<&str> {
    let (mut quoted, mut angled) = (false, false);
    typed
        .split(|c| {
            match c {
                '"' => quoted = !quoted,
                '<' if !quoted => angled = true,
                '>' if !quoted => angled = false,
                '\r' | '\n' => return true,
                ',' | ';' => return !quoted && !angled,
                _ => {}
            }
            false
        })
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect()
}

/// One recipient, either `name@domain.ending` or `Name <name@domain.ending>`.
///
/// # Errors
///
/// If there is no usable address in it.
pub fn parse_recipient(typed: &str) -> Result<Mailbox, AddressError> {
    let typed = typed.trim();
    let angled = typed
        .strip_suffix('>')
        .and_then(|rest| rest.rsplit_once('<'));
    let (name, address) = angled.unwrap_or(("", typed));
    let address = EmailAddress::parse(address)?;
    Ok(Mailbox::new(name, address.as_str()))
}

/// What stands in a recipient field, read back. What is no address yet is kept as it was
/// typed, so that a draft loses nothing; it is marked and never sent.
#[must_use]
pub fn typed_recipients(typed: &str) -> Vec<Mailbox> {
    split_recipients(typed)
        .into_iter()
        .map(|part| parse_recipient(part).unwrap_or_else(|_| Mailbox::new("", part)))
        .collect()
}

/// The recipients as they are typed into a field.
#[must_use]
pub fn recipient_text(recipients: &[Mailbox]) -> String {
    let written = |one: &Mailbox| {
        let (name, address) = (one.name(), one.address());
        if name.is_empty() {
            address.to_owned()
        } else if name.contains([',', ';', '<', '>']) {
            format!("\"{name}\" <{address}>")
        } else {
            format!("{name} <{address}>")
        }
    };
    recipients
        .iter()
        .map(written)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Whether every recipient has a usable address.
#[must_use]
pub fn all_usable(recipients: &[Mailbox]) -> bool {
    let usable = |one: &Mailbox| EmailAddress::parse(one.address()).is_ok();
    recipients.iter().all(usable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pasted_list_is_cut_between_people_only() {
        let typed = "\"Doe, Jo\" <jo@example.org>; max@example.org,\nkim@example.org, ";

        assert_eq!(
            split_recipients(typed),
            [
                "\"Doe, Jo\" <jo@example.org>",
                "max@example.org",
                "kim@example.org"
            ]
        );
    }

    #[test]
    fn a_name_and_an_address_are_read() {
        let jo = parse_recipient("\"Doe, Jo\" <jo@Example.ORG>").unwrap();

        assert_eq!((jo.name(), jo.address()), ("Doe, Jo", "jo@example.org"));
        assert_eq!(parse_recipient("jo@example.org").unwrap().name(), "");
    }

    #[test]
    fn a_field_comes_back_as_it_was_read() {
        let typed = "\"Doe, Jo\" <jo@example.org>, Max <max@example.org>, kim@ex";

        let read = typed_recipients(typed);

        assert_eq!(recipient_text(&read), typed);
        assert!(!all_usable(&read));
        assert!(all_usable(&read[..2]));
        assert_eq!(recipient_text(&[]), "");
    }

    #[test]
    fn what_has_no_usable_address_is_refused() {
        for typed in ["", "Jo Doe", "Jo <jo>", "jo@example.org\r\nBcc: a@b.de"] {
            assert!(parse_recipient(typed).is_err(), "{typed}");
        }
    }
}
