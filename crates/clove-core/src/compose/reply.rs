//! Who an answer goes to.

use crate::mail::Mailbox;

/// What a received mail says about where answers belong.
#[derive(Clone, Default)]
pub struct Original {
    /// Its sender.
    pub from: Mailbox,
    /// Where the sender wants answers, mostly empty.
    pub reply_to: Vec<Mailbox>,
    /// Its recipients.
    pub to: Vec<Mailbox>,
    /// Its recipients of a copy.
    pub cc: Vec<Mailbox>,
    /// The address of the mailing list it came through.
    pub list: Option<String>,
}

/// The recipient fields of an answer.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Recipients {
    /// To.
    pub to: Vec<Mailbox>,
    /// Cc.
    pub cc: Vec<Mailbox>,
}

fn same(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

fn is_own(mailbox: &Mailbox, own: &[&str]) -> bool {
    own.iter().any(|address| same(address, mailbox.address()))
}

/// Whom a plain answer goes to. A mailing list that asks for answers to itself is passed
/// over, so that "reply" stays between two people.
fn answer_to(original: &Original) -> Vec<Mailbox> {
    let is_list = |mailbox: &Mailbox| {
        let list = original.list.as_deref();
        list.is_some_and(|list| same(list, mailbox.address()))
    };
    let wanted: Vec<Mailbox> = original
        .reply_to
        .iter()
        .filter(|mailbox| !is_list(mailbox))
        .cloned()
        .collect();
    if wanted.is_empty() {
        vec![original.from.clone()]
    } else {
        wanted
    }
}

/// "Reply": to the sender, or to the earlier recipients if the mail is one's own.
#[must_use]
pub fn reply(original: &Original, own: &[&str]) -> Recipients {
    let to = if is_own(&original.from, own) {
        original.to.clone()
    } else {
        answer_to(original)
    };
    Recipients { to, cc: Vec::new() }
}

/// "Reply to all": everyone but oneself, each only once. A list mail goes to the list.
#[must_use]
pub fn reply_all(original: &Original, own: &[&str]) -> Recipients {
    if let Some(list) = &original.list {
        let to = vec![Mailbox::new("", list)];
        return Recipients { to, cc: Vec::new() };
    }
    let mut seen: Vec<String> = own.iter().map(|a| a.to_ascii_lowercase()).collect();
    let mut once = |mailbox: &&Mailbox| {
        let address = mailbox.address().to_ascii_lowercase();
        let new = !address.is_empty() && !seen.contains(&address);
        seen.push(address);
        new
    };
    let first = reply(original, own).to;
    let others = original.to.iter();
    let to: Vec<Mailbox> = first
        .iter()
        .chain(others)
        .filter(&mut once)
        .cloned()
        .collect();
    let cc = original.cc.iter().filter(&mut once).cloned().collect();
    if to.is_empty() {
        // A mail to oneself still has somebody to answer.
        return Recipients { to: first, cc };
    }
    Recipients { to, cc }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWN: &[&str] = &["me@example.org", "alias@example.org"];

    fn boxes(addresses: &[&str]) -> Vec<Mailbox> {
        addresses.iter().map(|a| Mailbox::new("", a)).collect()
    }

    fn addresses(boxes: &[Mailbox]) -> Vec<&str> {
        boxes.iter().map(Mailbox::address).collect()
    }

    fn mail() -> Original {
        Original {
            from: Mailbox::new("Jo", "jo@example.org"),
            to: boxes(&["ME@example.org", "kim@example.org"]),
            cc: boxes(&["alias@example.org", "Kim@example.org", "max@example.org"]),
            ..Original::default()
        }
    }

    #[test]
    fn reply_goes_to_the_sender_or_where_they_want_it() {
        let mut original = mail();
        assert_eq!(addresses(&reply(&original, OWN).to), ["jo@example.org"]);

        original.reply_to = boxes(&["desk@example.org"]);
        assert_eq!(addresses(&reply(&original, OWN).to), ["desk@example.org"]);
    }

    #[test]
    fn reply_to_all_leaves_out_oneself_and_doubles() {
        let all = reply_all(&mail(), OWN);

        assert_eq!(addresses(&all.to), ["jo@example.org", "kim@example.org"]);
        assert_eq!(addresses(&all.cc), ["max@example.org"]);
    }

    #[test]
    fn answering_ones_own_mail_goes_to_the_same_people() {
        let mut original = mail();
        original.from = Mailbox::new("Me", "me@example.org");

        assert_eq!(
            addresses(&reply(&original, OWN).to),
            ["ME@example.org", "kim@example.org"]
        );
        assert_eq!(
            addresses(&reply_all(&original, OWN).to),
            ["kim@example.org"]
        );
    }

    #[test]
    fn a_list_mail_is_answered_to_the_sender_and_to_all_at_the_list() {
        let mut original = mail();
        original.list = Some("list@example.org".to_owned());
        original.reply_to = boxes(&["list@example.org"]);

        assert_eq!(addresses(&reply(&original, OWN).to), ["jo@example.org"]);
        assert_eq!(
            addresses(&reply_all(&original, OWN).to),
            ["list@example.org"]
        );
    }

    #[test]
    fn a_note_to_oneself_keeps_a_recipient() {
        let note = Original {
            from: Mailbox::new("", "me@example.org"),
            to: boxes(&["me@example.org"]),
            ..Original::default()
        };

        assert_eq!(addresses(&reply_all(&note, OWN).to), ["me@example.org"]);
    }
}
