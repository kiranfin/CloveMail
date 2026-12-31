//! Which known people are offered while a recipient is typed.

use std::fmt;

/// Somebody the user wrote to or got mail from.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Contact {
    /// The name last seen with the address, empty if there was none.
    pub name: String,
    /// The address.
    pub address: String,
    /// How often the user wrote to it.
    pub written: u32,
    /// How often mail came from it.
    pub received: u32,
    /// When it was last seen, in seconds since 1970.
    pub last_seen: i64,
}

impl fmt::Debug for Contact {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Contact(..)")
    }
}

/// Whether the address or a word of the name starts with `typed`, which is in small letters.
fn matches(contact: &Contact, typed: &str) -> bool {
    let name = contact.name.to_lowercase();
    contact.address.to_lowercase().starts_with(typed)
        || name.starts_with(typed)
        || name
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| word.starts_with(typed))
}

/// At most `limit` people that fit what was typed and are not `taken` yet: those written to
/// first, then the ones seen most and last.
#[must_use]
pub fn suggest<'a>(
    contacts: &'a [Contact],
    typed: &str,
    taken: &[&str],
    limit: usize,
) -> Vec<&'a Contact> {
    let typed = typed.trim().to_lowercase();
    if typed.is_empty() {
        return Vec::new();
    }
    let free = |contact: &&Contact| {
        !taken
            .iter()
            .any(|address| address.eq_ignore_ascii_case(&contact.address))
    };
    let mut found: Vec<&Contact> = contacts
        .iter()
        .filter(free)
        .filter(|contact| matches(contact, &typed))
        .collect();
    found.sort_by(|a, b| {
        (b.written > 0)
            .cmp(&(a.written > 0))
            .then(b.written.cmp(&a.written))
            .then(b.received.cmp(&a.received))
            .then(b.last_seen.cmp(&a.last_seen))
            .then(a.address.cmp(&b.address))
    });
    found.truncate(limit);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contact(name: &str, address: &str, written: u32, received: u32) -> Contact {
        Contact {
            name: name.to_owned(),
            address: address.to_owned(),
            written,
            received,
            last_seen: 0,
        }
    }

    fn known() -> Vec<Contact> {
        vec![
            contact("Shop", "max-news@example.org", 0, 90),
            contact("Jo Maxwell", "jo@example.org", 2, 0),
            contact("Max Muster", "muster@example.org", 7, 1),
            contact("", "kim@example.org", 1, 1),
        ]
    }

    fn found(typed: &str, taken: &[&str], limit: usize) -> Vec<String> {
        let known = known();
        let found = suggest(&known, typed, taken, limit);
        found.iter().map(|one| one.address.clone()).collect()
    }

    #[test]
    fn those_written_to_come_first() {
        assert_eq!(
            found("Max", &[], 5),
            [
                "muster@example.org",
                "jo@example.org",
                "max-news@example.org"
            ]
        );
        assert_eq!(found("max", &[], 1), ["muster@example.org"]);
    }

    #[test]
    fn the_start_of_a_word_or_of_the_address_fits() {
        assert_eq!(found("must", &[], 5), ["muster@example.org"]);
        assert_eq!(found("kim@", &[], 5), ["kim@example.org"]);
        assert_eq!(found("xwell", &[], 5).len(), 0);
        assert_eq!(found(" ", &[], 5).len(), 0);
    }

    #[test]
    fn who_is_named_already_is_not_offered_again() {
        assert_eq!(
            found("max m", &["MUSTER@example.org"], 5),
            Vec::<String>::new()
        );
        assert!(!format!("{:?}", known()).contains("example"));
    }
}
