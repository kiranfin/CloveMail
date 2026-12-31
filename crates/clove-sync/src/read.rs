//! Turns what a server sends into what the app keeps. All of it is written by strangers: names
//! and subjects are cleaned here, and HTML stays untrusted until it is drawn.

use clove_core::{
    mail::{
        Attachment, Body, Checks, Envelope, InlinePicture, Mailbox, ReplyHeaders, clean_subject,
        preview, safe_file_name,
    },
    mail_html,
};
use mail_parser::{AddressList, Message, MessageParser, MessagePart, PartKind};

/// The largest picture inside a mail that is kept, and all of one mail together.
const PICTURE: usize = 8 * 1024 * 1024;
const PICTURES: usize = 20 * 1024 * 1024;
/// More recipients, references or files of one mail than this are left out, so that a mail
/// made of millions of them stays small to keep and quick to draw.
const RECIPIENTS: usize = 1000;
const REFERENCES: usize = 100;
const FILES: usize = 500;
/// Longest `Message-ID` and media type that are kept, in bytes. Real ones are far shorter.
const ID: usize = 1000;
const MEDIA_TYPE: usize = 200;

fn kept_id(id: &str) -> Option<String> {
    (id.len() <= ID).then(|| id.to_owned())
}

/// The content of a mail as it is saved.
#[derive(Default)]
pub(crate) struct Content {
    pub(crate) body: Body,
    pub(crate) attachments: Vec<Attachment>,
    pub(crate) preview: String,
}

pub(crate) fn mailboxes(list: Option<AddressList<'_>>) -> Vec<Mailbox> {
    let all = list.into_iter().flat_map(|list| list.mailboxes());
    all.take(RECIPIENTS)
        .map(|one| {
            Mailbox::new(
                one.name().unwrap_or_default(),
                one.address().unwrap_or_default(),
            )
        })
        .collect()
}

/// What the header of a mail says. A header that cannot be read gives an empty one, so that
/// the mail still shows.
pub(crate) fn envelope(header: &[u8], received: i64, size: u32) -> Envelope {
    let known = Envelope {
        received,
        size,
        ..Envelope::default()
    };
    let Some(message) = MessageParser::default().parse_headers(header) else {
        return known;
    };
    let replied = message.in_reply_to().and_then(|list| list.first());
    Envelope {
        message_id: message.message_id().and_then(kept_id),
        in_reply_to: replied.and_then(kept_id),
        from: mailboxes(message.from())
            .into_iter()
            .next()
            .unwrap_or_default(),
        to: mailboxes(message.to()),
        cc: mailboxes(message.cc()),
        subject: clean_subject(message.subject().unwrap_or_default()),
        list: list_id(&message),
        checks: checks(&message),
        bulk: message.headers().get("List-Unsubscribe").is_some(),
        urgent: urgent(&message),
        ..known
    }
}

/// Whether one of the headers for it says that the mail is urgent.
fn urgent(message: &Message<'_>) -> bool {
    let says = |name: &str, marks: &[&str]| {
        let header = message.headers().get(name);
        let raw = header.map_or(&[][..], |header| header.raw_value());
        let value = String::from_utf8_lossy(raw);
        let value = value.trim().to_ascii_lowercase();
        marks.iter().any(|mark| value.starts_with(mark))
    };
    says("X-Priority", &["1", "2"])
        || says("Importance", &["high"])
        || says("Priority", &["urgent"])
}

/// The name a mailing list gives itself in `List-Id`, without the words around it.
fn list_id(message: &Message<'_>) -> Option<String> {
    let named = mailboxes(message.list_id()).into_iter().next()?;
    let id = named.address().to_lowercase();
    (!id.is_empty()).then_some(id)
}

/// What the provider found about the sender. It writes its header above those that came with
/// the mail, so only the first one is believed.
fn checks(message: &Message<'_>) -> Checks {
    let first = message.headers().all("Authentication-Results").next();
    first.map_or_else(Checks::default, |header| {
        Checks::read(&String::from_utf8_lossy(header.raw_value()))
    })
}

/// The address a mailing list takes mails at, from its `mailto:` link.
fn list_address(message: &Message<'_>) -> Option<String> {
    mailboxes(message.list_post()).into_iter().find_map(|one| {
        let (scheme, rest) = one.address().split_once(':')?;
        let address = rest.split('?').next().unwrap_or_default();
        (scheme.eq_ignore_ascii_case("mailto") && address.contains('@')).then(|| address.to_owned())
    })
}

fn reply_headers(message: &Message<'_>) -> ReplyHeaders {
    let references = message.references().into_iter().flat_map(|ids| ids.iter());
    let mut references: Vec<String> = references.filter_map(kept_id).collect();
    // The newest ones stand last, and an answer is threaded by them.
    references.drain(..references.len().saturating_sub(REFERENCES));
    ReplyHeaders {
        reply_to: mailboxes(message.reply_to()),
        references,
        list: list_address(message),
    }
}

/// The text of the first part that is of the wanted kind. The parser would otherwise make
/// HTML of plain text and the other way round.
pub(crate) fn part_text<'m>(
    parts: impl Iterator<Item = MessagePart<'m>>,
    html: bool,
) -> Option<String> {
    let mut wanted = parts.filter(|part| match part.kind() {
        PartKind::Html => html,
        PartKind::Text => !html,
        _ => false,
    });
    let part = wanted.next()?;
    let text = if html {
        part.message().body_html(0)
    } else {
        part.message().body_text(0)
    };
    text.map(std::borrow::Cow::into_owned)
}

pub(crate) fn attachment(part: MessagePart<'_>) -> Attachment {
    let kind = part.content_type();
    let media_type = kind.and_then(|kind| {
        let subtype = kind.subtype()?;
        Some(format!("{}/{subtype}", kind.ctype()).to_ascii_lowercase())
    });
    let media_type = media_type.filter(|kind| kind.len() <= MEDIA_TYPE);
    Attachment {
        name: safe_file_name(part.attachment_name().unwrap_or_default()),
        media_type: media_type.unwrap_or_else(|| "application/octet-stream".to_owned()),
        size: part.decoded().len() as u64,
        part: part.id(),
    }
}

/// The pictures the HTML may name by their `Content-ID`.
fn inline_pictures(message: &Message<'_>) -> Vec<InlinePicture> {
    let mut room = PICTURES;
    let parts = message.parts();
    let pictures = parts.filter_map(|part| {
        let id = part.content_id()?.trim_matches(['<', '>']).to_owned();
        let image = part
            .content_type()
            .is_some_and(|kind| kind.ctype().eq_ignore_ascii_case("image"));
        let data = part.decoded();
        if !image || data.len() > PICTURE || data.len() > room {
            return None;
        }
        room -= data.len();
        Some(InlinePicture {
            id,
            data: data.into_owned(),
        })
    });
    pictures.collect()
}

/// The file in `part` of a whole mail, as it was before it was encoded for the mail.
pub(crate) fn file(raw: &[u8], part: u32) -> Option<Vec<u8>> {
    let message = MessageParser::default().parse(raw)?;
    Some(message.part(part)?.decoded().into_owned())
}

/// A picture the HTML shows in its place is not listed as a file too.
fn shown_inside(part: &MessagePart<'_>, html: Option<&str>) -> bool {
    let attached = part
        .content_disposition()
        .is_some_and(|how| how.ctype().eq_ignore_ascii_case("attachment"));
    let named = part.content_id().zip(html).is_some_and(|(id, html)| {
        let id = id.trim_matches(['<', '>']);
        html.contains(&format!("cid:{id}"))
    });
    named && !attached
}

/// The content of a whole mail. One that cannot be read is empty, not missing, so that it is
/// not asked for again and again.
pub(crate) fn content(raw: &[u8]) -> Content {
    let Some(message) = MessageParser::default().parse(raw) else {
        let body = Body {
            headers: Some(ReplyHeaders::default()),
            ..Body::default()
        };
        return Content {
            body,
            ..Content::default()
        };
    };
    let body = Body {
        text: part_text(message.text_body(), false),
        html: part_text(message.html_body(), true),
        pictures: inline_pictures(&message),
        headers: Some(reply_headers(&message)),
    };
    let words = match (&body.text, &body.html) {
        (Some(text), _) => preview(text),
        (None, Some(html)) => preview(&mail_html::parse(html).text()),
        (None, None) => String::new(),
    };
    let files = message.attachments();
    let files = files.filter(|part| !shown_inside(part, body.html.as_deref()));
    Content {
        attachments: files.take(FILES).map(attachment).collect(),
        preview: words,
        body,
    }
}

#[cfg(test)]
mod random;

#[cfg(test)]
mod tests {
    use super::*;

    const MAIL: &str = "From: \"Max  Muster\" <max@example.org>\r\n\
        To: jo@example.org, Kim <kim@example.org>\r\n\
        Subject: =?utf-8?q?Gr=C3=BC=C3=9Fe?=\r\n\
        Message-ID: <two@example.org>\r\n\
        In-Reply-To: <one@example.org>\r\n\
        Content-Type: multipart/mixed; boundary=x\r\n\
        \r\n\
        --x\r\n\
        Content-Type: text/html; charset=utf-8\r\n\
        \r\n\
        <p>Hallo <b>Jo</b></p>\r\n\
        --x\r\n\
        Content-Type: application/pdf\r\n\
        Content-Disposition: attachment; filename=\"../CON.pdf\"\r\n\
        \r\n\
        12345\r\n\
        --x--\r\n";

    #[test]
    fn a_header_becomes_a_clean_envelope() {
        let envelope = envelope(MAIL.as_bytes(), 7, 100);

        assert_eq!(envelope.from.name(), "Max Muster");
        assert_eq!(envelope.to.len(), 2);
        assert_eq!(envelope.subject, "Grüße");
        assert_eq!(envelope.message_id.as_deref(), Some("two@example.org"));
        assert_eq!(envelope.in_reply_to.as_deref(), Some("one@example.org"));
        assert_eq!((envelope.received, envelope.size), (7, 100));
    }

    #[test]
    fn newsletters_and_urgent_mails_say_so_in_their_header() {
        let news = envelope(b"List-Unsubscribe: <mailto:off@example.org>\r\n\r\n", 0, 0);
        assert!(news.bulk && !news.urgent);
        for header in [
            "X-Priority: 1 (Highest)",
            "Importance: High",
            "Priority: urgent",
        ] {
            let raw = format!("{header}\r\n\r\n");
            assert!(envelope(raw.as_bytes(), 0, 0).urgent, "{header}");
        }
        let usual = envelope(b"X-Priority: 3\r\nImportance: normal\r\n\r\n", 0, 0);
        assert!(!usual.urgent && !usual.bulk);
    }

    #[test]
    fn a_mailing_list_is_named_by_its_list_id() {
        let raw = "List-Id: Shop News <News.Shop.Example>\r\n\r\n";

        let list = envelope(raw.as_bytes(), 0, 0).list;

        assert_eq!(list.as_deref(), Some("news.shop.example"));
        assert_eq!(envelope(b"Subject: x\r\n\r\n", 0, 0).list, None);
    }

    #[test]
    fn a_mail_of_html_keeps_no_made_up_text_and_its_file_gets_a_safe_name() {
        let content = content(MAIL.as_bytes());

        assert_eq!(content.body.text, None);
        assert!(content.body.html.unwrap().contains("<b>Jo</b>"));
        assert_eq!(content.preview, "Hallo Jo");
        let file = &content.attachments[0];
        assert_eq!((file.name.as_str(), file.size), ("_CON.pdf", 5));
        assert_eq!(file.media_type, "application/pdf");
    }

    #[test]
    fn pictures_inside_a_mail_are_kept_by_their_content_id() {
        let raw = "Content-Type: multipart/related; boundary=x\r\n\r\n\
            --x\r\nContent-Type: text/html\r\n\r\n<img src=cid:logo@x>\r\n\
            --x\r\nContent-Type: image/png\r\nContent-ID: <logo@x>\r\n\
            Content-Transfer-Encoding: base64\r\n\r\niVBORw==\r\n\
            --x\r\nContent-Type: text/plain\r\nContent-ID: <words@x>\r\n\r\nno picture\r\n\
            --x--\r\n";

        let pictures = content(raw.as_bytes()).body.pictures;

        assert_eq!(pictures.len(), 1);
        assert_eq!(
            content(raw.as_bytes()).attachments.len(),
            1,
            "the logo is no file"
        );
        assert_eq!(pictures[0].id, "logo@x");
        assert_eq!(pictures[0].data, [0x89, b'P', b'N', b'G']);
    }

    #[test]
    fn a_file_comes_out_of_its_part_as_it_was() {
        let part = content(MAIL.as_bytes()).attachments[0].part;

        assert_eq!(file(MAIL.as_bytes(), part).unwrap(), b"12345");
        assert_eq!(file(MAIL.as_bytes(), 99), None);
    }

    #[test]
    fn what_an_answer_needs_is_read_from_the_header() {
        let raw = "Reply-To: Desk <desk@example.org>\r\n\
            References: <a@x> <b@x>\r\n\
            List-Post: <mailto:list@example.org?subject=x>\r\n\r\nHi";

        let headers = content(raw.as_bytes()).body.headers.unwrap();

        assert_eq!(headers.reply_to[0].address(), "desk@example.org");
        assert_eq!(headers.references, ["a@x", "b@x"]);
        assert_eq!(headers.list.as_deref(), Some("list@example.org"));
        let closed = content(b"List-Post: NO\r\n\r\nHi").body.headers.unwrap();
        assert_eq!(closed.list, None);
    }

    #[test]
    fn a_plain_mail_has_text_and_no_html() {
        let content = content(b"Subject: x\r\n\r\nNur Text\r\n> Zitat\r\n");

        assert_eq!(content.body.html, None);
        assert_eq!(content.preview, "Nur Text");
    }

    #[test]
    fn a_mail_made_of_endless_lists_is_kept_small() {
        let many = |of: &dyn Fn(usize) -> String| (0..2000).map(of).collect::<Vec<_>>();
        let to = many(&|at| format!("a{at}@example.org")).join(", ");
        let references = many(&|at| format!("<{at}@x>")).join(" ");
        let files =
            many(&|_| "--x\r\nContent-Disposition: attachment; filename=a\r\n\r\n1\r\n".to_owned());
        let raw = format!(
            "To: {to}\r\nReferences: {references}\r\nMessage-ID: <{}@x>\r\n\
             Content-Type: multipart/mixed; boundary=x\r\n\r\n{}--x--\r\n",
            "i".repeat(5000),
            files.concat()
        );

        let envelope = envelope(raw.as_bytes(), 0, 0);
        let content = content(raw.as_bytes());

        assert_eq!(envelope.to.len(), RECIPIENTS);
        assert_eq!(envelope.message_id, None);
        let references = content.body.headers.unwrap().references;
        assert_eq!(references.len(), REFERENCES);
        assert_eq!(references.last().map(String::as_str), Some("1999@x"));
        assert_eq!(content.attachments.len(), FILES);
    }
}
