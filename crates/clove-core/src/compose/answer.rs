//! The draft that answers or forwards a received mail.

use super::{
    Draft, Identity, Original, Thread, quoted, reply, reply_all, reply_sender, reply_subject,
    reply_thread, subject::forward_subject,
};
use crate::mail::{AccountId, Envelope, ReplyHeaders};

/// What the user wants to do with a mail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// To the sender.
    Reply,
    /// To everyone who got it.
    ReplyAll,
    /// To somebody else.
    Forward,
}

/// The mail that is answered.
pub struct Answered<'a> {
    /// The account it is in.
    pub account: AccountId,
    /// What its header says.
    pub envelope: &'a Envelope,
    /// What only an answer needs of the header.
    pub headers: &'a ReplyHeaders,
    /// Its text without any looks.
    pub text: &'a str,
    /// The words above the quote, saying who wrote it when.
    pub intro: &'a str,
}

/// Words of a stranger that stand above a quote. Without brackets they cannot turn into a
/// link that hides where it leads.
#[must_use]
pub fn in_intro(words: &str) -> String {
    words.replace(['[', ']', '<', '>'], "")
}

/// The draft with sender, recipients, subject, conversation and the quote below the place
/// where writing starts. `None` without an address to send from.
#[must_use]
pub fn answer(kind: Answer, mail: &Answered<'_>, identities: &[Identity]) -> Option<Draft> {
    let envelope = mail.envelope;
    let named: Vec<_> = envelope.to.iter().chain(&envelope.cc).cloned().collect();
    let sender = reply_sender(identities, mail.account, &named)?;
    let mut draft = Draft::new(sender.account, sender.address.clone());
    if !mail.text.trim().is_empty() || kind == Answer::Forward {
        draft.text = format!("\n\n{}", quoted(mail.intro, mail.text));
    }
    if kind == Answer::Forward {
        draft.subject = forward_subject(&envelope.subject);
        return Some(draft);
    }
    let original = Original {
        from: envelope.from.clone(),
        reply_to: mail.headers.reply_to.clone(),
        to: envelope.to.clone(),
        cc: envelope.cc.clone(),
        list: mail.headers.list.clone(),
    };
    let own: Vec<&str> = identities.iter().map(|i| i.address.as_str()).collect();
    let recipients = match kind {
        Answer::ReplyAll => reply_all(&original, &own),
        _ => reply(&original, &own),
    };
    draft.to = recipients.to;
    draft.cc = recipients.cc;
    draft.subject = reply_subject(&envelope.subject);
    draft.thread = thread(mail);
    Some(draft)
}

fn thread(mail: &Answered<'_>) -> Thread {
    reply_thread(
        mail.envelope.message_id.as_deref(),
        mail.envelope.in_reply_to.as_deref(),
        &mail.headers.references,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mail::Mailbox;

    fn identities() -> Vec<Identity> {
        [(1, "jo@example.org"), (2, "work@example.org")]
            .map(|(account, address)| Identity {
                account: AccountId(account),
                address: address.to_owned(),
            })
            .to_vec()
    }

    fn envelope() -> Envelope {
        Envelope {
            message_id: Some("b@x".to_owned()),
            from: Mailbox::new("Max", "max@example.org"),
            to: vec![
                Mailbox::new("", "work@example.org"),
                Mailbox::new("", "kim@example.org"),
            ],
            subject: "AW: Plan".to_owned(),
            ..Envelope::default()
        }
    }

    fn drafted(kind: Answer, text: &str) -> Draft {
        let headers = ReplyHeaders {
            references: vec!["a@x".to_owned()],
            ..ReplyHeaders::default()
        };
        let envelope = envelope();
        let mail = Answered {
            account: AccountId(1),
            envelope: &envelope,
            headers: &headers,
            text,
            intro: "Max wrote:",
        };
        answer(kind, &mail, &identities()).unwrap()
    }

    fn addresses(boxes: &[Mailbox]) -> Vec<&str> {
        boxes.iter().map(Mailbox::address).collect()
    }

    #[test]
    fn a_reply_comes_from_the_address_written_to_and_quotes_below() {
        let draft = drafted(Answer::Reply, "Hello");

        assert_eq!(draft.from, "work@example.org");
        assert_eq!(addresses(&draft.to), ["max@example.org"]);
        assert_eq!(draft.subject, "Re: Plan");
        assert_eq!(draft.text, "\n\nMax wrote:\n> Hello\n");
        assert_eq!(draft.cursor, 0);
        assert_eq!(draft.thread.references, ["a@x", "b@x"]);
    }

    #[test]
    fn reply_to_all_takes_the_others_along() {
        let draft = drafted(Answer::ReplyAll, "");

        assert_eq!(addresses(&draft.to), ["max@example.org", "kim@example.org"]);
        assert_eq!(draft.text, "", "nothing to quote");
    }

    #[test]
    fn forwarding_has_no_recipient_and_no_conversation() {
        let draft = drafted(Answer::Forward, "Hello");

        assert!(draft.to.is_empty() && draft.thread.in_reply_to.is_none());
        assert_eq!(draft.subject, "Fwd: AW: Plan");
        assert!(draft.text.ends_with("> Hello\n"));
    }

    #[test]
    fn a_name_cannot_hide_a_link_above_the_quote() {
        assert_eq!(
            in_intro("[Bank](https://evil.example)"),
            "Bank(https://evil.example)"
        );
    }
}
