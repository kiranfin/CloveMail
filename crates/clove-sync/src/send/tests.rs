//! The finished bytes, compared as they are and read back the way a receiver reads them.

use std::time::{Duration, SystemTime};

use clove_core::{
    compose::{Draft, Thread},
    mail::{AccountId, Mailbox},
};
use mail_parser::{Message, MessageParser};

use super::{message::draft_copy, *};

const ID: &str = "<0123@example.org>";

fn draft(text: &str) -> Draft {
    let mut draft = Draft::new(AccountId(1), "me@example.org".to_owned());
    draft.to = vec![Mailbox::new("Jo", "jo@example.org")];
    draft.subject = "Hello".to_owned();
    draft.text = text.to_owned();
    draft
}

fn build(draft: &Draft, files: &[OutgoingFile]) -> Built {
    build_mail(&Outgoing {
        draft,
        sender_name: "Kim",
        files,
        message_id: ID,
        date: SystemTime::UNIX_EPOCH + Duration::from_hours(500_000),
    })
    .unwrap()
}

fn read(bytes: &[u8]) -> Message<'_> {
    MessageParser::default().parse(bytes).unwrap()
}

fn written(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}

fn file(name: &str, media_type: &str, data: &[u8]) -> OutgoingFile {
    OutgoingFile {
        name: name.to_owned(),
        media_type: media_type.to_owned(),
        data: data.to_vec(),
    }
}

#[test]
fn a_plain_mail_is_exactly_these_bytes() {
    let built = build(&draft("Hi Jo,\nsee you."), &[]);

    assert_eq!(
        written(&built.wire),
        "From: Kim <me@example.org>\r\n\
         Date: Fri, 15 Jan 2027 08:00:00 +0000\r\n\
         Message-ID: <0123@example.org>\r\n\
         To: Jo <jo@example.org>\r\n\
         Subject: Hello\r\n\
         MIME-Version: 1.0\r\n\
         Content-Type: text/plain; charset=utf-8\r\n\
         Content-Transfer-Encoding: 7bit\r\n\
         \r\n\
         Hi Jo,\r\n\
         see you.\r\n"
    );
    assert_eq!(built.sent_copy, built.wire);
    assert_eq!(built.from, "me@example.org");
}

#[test]
fn formatting_and_files_are_read_back() {
    let files = [file(
        r"C:\Users\someone\Über uns.pdf",
        "application/pdf",
        b"%PDF",
    )];

    let built = build(&draft("**Grüße**"), &files);
    let mail = read(&built.wire);

    assert_eq!(mail.body_text(0).unwrap().trim_end(), "**Grüße**");
    assert!(
        mail.body_html(0)
            .unwrap()
            .contains("<strong>Grüße</strong>")
    );
    let attached = mail.attachments().next().unwrap();
    assert_eq!(attached.attachment_name(), Some("Über uns.pdf"));
    assert_eq!(&*attached.decoded(), b"%PDF");
    assert!(!written(&built.wire).contains("someone"));
}

#[test]
fn blind_copies_are_in_the_envelope_and_the_kept_copy_only() {
    let mut draft = draft("Hi");
    draft.bcc = vec![
        Mailbox::new("", "secret@example.org"),
        Mailbox::new("", "jo@example.org"),
    ];

    let built = build(&draft, &[]);

    assert_eq!(built.recipients, ["jo@example.org", "secret@example.org"]);
    assert!(!written(&built.wire).contains("secret"));
    assert!(!written(&built.wire).contains("Bcc"));
    let copy = read(&built.sent_copy);
    let blind = copy.bcc().unwrap().first().unwrap();
    assert_eq!(blind.address(), Some("secret@example.org"));
}

#[test]
fn a_mail_with_blind_copies_only_can_be_built() {
    let mut draft = draft("Hi");
    draft.bcc = std::mem::take(&mut draft.to);

    assert_eq!(build(&draft, &[]).recipients, ["jo@example.org"]);
}

#[test]
fn nothing_about_this_pc_goes_with_it() {
    let id = new_message_id("me@example.org").unwrap();
    let built = build(&draft("**a**"), &[file("a.txt", "text/plain", b"a")]);
    let wire = written(&built.wire).to_lowercase();

    assert!(id.ends_with("@example.org>"), "{id}");
    assert_ne!(id, new_message_id("me@example.org").unwrap());
    for header in ["user-agent", "x-mailer", "localhost"] {
        assert!(!wire.contains(header), "{header}");
    }
    if let Ok(computer) = std::env::var("COMPUTERNAME") {
        assert!(!wire.contains(&computer.to_lowercase()));
    }
}

#[test]
fn nobody_smuggles_in_a_header() {
    let evil = "x\r\nBcc: thief@evil.example";
    let mut draft = draft("Hi");
    draft.subject = evil.to_owned();
    draft.to = vec![Mailbox::new(evil, "jo@example.org")];
    draft.thread = Thread {
        in_reply_to: Some(evil.to_owned()),
        references: vec![evil.to_owned(), "a@x".to_owned()],
    };

    let built = build(&draft, &[file(evil, "text/plain\r\nX: y", b"a")]);
    let mail = read(&built.wire);

    assert!(mail.bcc().is_none() && mail.in_reply_to().is_none());
    let references: Vec<&str> = mail.references().unwrap().iter().collect();
    assert_eq!(references, ["a@x"]);
    assert!(!written(&built.wire).contains("\r\nBcc:"));
    assert!(!written(&built.wire).contains("\r\nX:"));
}

#[test]
fn an_answer_names_its_conversation() {
    let mut draft = draft("Hi");
    draft.thread = Thread {
        in_reply_to: Some("b@x".to_owned()),
        references: vec!["<a@x>".to_owned(), "b@x".to_owned()],
    };

    let wire = build(&draft, &[]).wire;

    assert!(written(&wire).contains("\r\nIn-Reply-To: <b@x>\r\n"));
    assert!(written(&wire).contains("\r\nReferences: <a@x> <b@x>\r\n"));
}

#[test]
fn a_domain_with_umlauts_is_converted() {
    let mut draft = draft("Hi");
    draft.from = "me@müller.example".to_owned();
    draft.to = vec![Mailbox::new("", "jo@bücher.example")];

    let built = build(&draft, &[]);

    assert_eq!(built.from, "me@xn--mller-kva.example");
    assert_eq!(built.recipients, ["jo@xn--bcher-kva.example"]);
    assert!(written(&built.wire).is_ascii());
}

#[test]
fn a_forwarded_mail_is_attached_as_it_is() {
    let original = b"Subject: old\r\n\r\ntext\r\n";

    let built = build(&draft("Hi"), &[file("old.eml", "message/rfc822", original)]);
    let mail = read(&built.wire);

    let inner = mail.attachments().next().unwrap().nested().unwrap();
    assert_eq!(inner.subject(), Some("old"));
}

#[test]
fn a_mail_for_nobody_is_refused() {
    let mut draft = draft("Hi");
    draft.to.clear();

    let refused = build_mail(&Outgoing {
        draft: &draft,
        sender_name: "",
        files: &[],
        message_id: ID,
        date: SystemTime::UNIX_EPOCH,
    });

    assert_eq!(refused.unwrap_err(), BuildError::NoRecipient);
}

#[test]
fn a_draft_is_written_before_it_has_anyone_to_go_to() {
    let mut draft = draft("Half a mail");
    draft.to = vec![Mailbox::new("", "not yet")];
    draft.cc.clear();
    draft.bcc = vec![Mailbox::new("", "kim@example.org")];

    let bytes = draft_copy(&Outgoing {
        draft: &draft,
        sender_name: "Jo",
        files: &[],
        message_id: "<1@example.org>",
        date: SystemTime::UNIX_EPOCH,
    })
    .unwrap();

    let written = written(&bytes);
    assert!(written.starts_with("Bcc: kim@example.org\r\n"), "{written}");
    assert!(!written.contains("To: "), "{written}");
    assert!(written.contains("Half a mail"));
}
