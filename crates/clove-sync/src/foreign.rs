//! A draft of the server, written or changed on another device, as something that can be
//! written on here. All of it may come from a stranger, so names and subjects are cleaned.

use std::fmt;

use clove_core::{
    compose::{Thread, to_html},
    mail::{Mailbox, clean_subject},
    mail_html,
};
use mail_parser::{Message, MessageParser};

use crate::read::{attachment, mailboxes, part_text};

/// A file of such a draft.
pub struct ForeignFile {
    /// Its name, safe to save under.
    pub name: String,
    /// Such as `application/pdf`.
    pub media_type: String,
    /// The content.
    pub data: Vec<u8>,
}

/// What can be taken over of a draft.
pub struct ForeignDraft {
    /// The sender address as written there.
    pub from: String,
    /// To.
    pub to: Vec<Mailbox>,
    /// Cc.
    pub cc: Vec<Mailbox>,
    /// Bcc.
    pub bcc: Vec<Mailbox>,
    /// The subject.
    pub subject: String,
    /// The text, without its looks.
    pub text: String,
    /// The conversation it answers.
    pub thread: Thread,
    /// The files, pictures in the text among them.
    pub files: Vec<ForeignFile>,
    /// Whether it has looks that are lost once it is changed here.
    pub loses_formatting: bool,
}

impl fmt::Debug for ForeignDraft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ForeignDraft")
            .field("files", &self.files.len())
            .field("loses_formatting", &self.loses_formatting)
            .finish_non_exhaustive()
    }
}

fn lines(text: &str) -> String {
    text.replace("\r\n", "\n").trim_end().to_owned()
}

/// Whether the HTML is more than what the composer itself would make of the text.
fn has_looks(text: &str, html: Option<&str>) -> bool {
    html.is_some_and(|html| to_html(text).map(|made| lines(&made)) != Some(lines(html)))
}

fn thread(message: &Message<'_>) -> Thread {
    let replied = message.in_reply_to().and_then(|ids| ids.first());
    let references = message.references().into_iter().flat_map(|ids| ids.iter());
    Thread {
        in_reply_to: replied.map(str::to_owned),
        references: references.map(str::to_owned).collect(),
    }
}

/// The draft in the bytes of a whole mail, `None` if they are no mail.
#[must_use]
pub fn read_draft(raw: &[u8]) -> Option<ForeignDraft> {
    let message = MessageParser::default().parse(raw)?;
    let html = part_text(message.html_body(), true);
    let plain = part_text(message.text_body(), false);
    let text = match (&plain, &html) {
        (Some(text), _) => lines(text),
        (None, Some(html)) => mail_html::parse(html).text(),
        (None, None) => String::new(),
    };
    let files = message.attachments().map(|part| {
        let data = part.decoded().into_owned();
        let known = attachment(part);
        ForeignFile {
            name: known.name,
            media_type: known.media_type,
            data,
        }
    });
    let from = mailboxes(message.from()).into_iter().next();
    Some(ForeignDraft {
        from: from.map_or_else(String::new, |one| one.address().to_owned()),
        to: mailboxes(message.to()),
        cc: mailboxes(message.cc()),
        bcc: mailboxes(message.bcc()),
        subject: clean_subject(message.subject().unwrap_or_default()),
        loses_formatting: has_looks(&text, html.as_deref()),
        thread: thread(&message),
        files: files.collect(),
        text,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: &str = "From: jo@example.org\r\n\
        To: max@example.org\r\n\
        Bcc: kim@example.org\r\n\
        Subject: Plan\r\n\
        In-Reply-To: <a@x>\r\n\
        References: <b@x> <a@x>\r\n\
        Content-Type: multipart/mixed; boundary=x\r\n\
        \r\n\
        --x\r\n\
        Content-Type: text/plain\r\n\
        \r\n\
        Line one\r\nLine two\r\n\
        --x\r\n\
        Content-Type: application/pdf\r\n\
        Content-Disposition: attachment; filename=\"../p.pdf\"\r\n\
        \r\n\
        %PDF\r\n\
        --x--\r\n";

    #[test]
    fn a_plain_draft_comes_over_whole() {
        let draft = read_draft(PLAIN.as_bytes()).unwrap();

        assert_eq!(draft.from, "jo@example.org");
        assert_eq!(draft.bcc[0].address(), "kim@example.org");
        assert_eq!(draft.text, "Line one\nLine two");
        assert_eq!(draft.thread.in_reply_to.as_deref(), Some("a@x"));
        assert_eq!(draft.thread.references, ["b@x", "a@x"]);
        assert_eq!(draft.files[0].name, "p.pdf");
        assert_eq!(draft.files[0].data, b"%PDF");
        assert!(!draft.loses_formatting);
    }

    #[test]
    fn looks_of_another_program_are_noticed() {
        let raw = "Content-Type: text/html\r\n\r\n<p style=\"color:red\">Red</p>";

        let draft = read_draft(raw.as_bytes()).unwrap();

        assert_eq!(draft.text.trim(), "Red");
        assert!(draft.loses_formatting);
    }
}
