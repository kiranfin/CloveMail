//! A draft becomes the bytes that are sent and the copy that is kept.

use std::{fmt, time::SystemTime};

use clove_core::{compose::Draft, mail::clean_subject};
use lettre::{
    Address, Message,
    address::Envelope,
    message::{
        MessageBuilder,
        header::{Bcc, Headers},
    },
};

use super::{
    BuildError, OutgoingFile,
    address::{all_named, named, wire_address},
    parts::{Content, content},
};

/// Everything a mail is made of.
#[derive(Clone, Copy)]
pub struct Outgoing<'a> {
    /// What was written.
    pub draft: &'a Draft,
    /// The name shown beside the sender address.
    pub sender_name: &'a str,
    /// The attached files.
    pub files: &'a [OutgoingFile],
    /// From [`new_message_id`](super::new_message_id), kept to find the mail again.
    pub message_id: &'a str,
    /// When it is sent.
    pub date: SystemTime,
}

/// A finished mail.
pub struct Built {
    /// The bytes that go to the server. They hold no `Bcc`.
    pub wire: Vec<u8>,
    /// The same with the `Bcc` line, for the sent folder.
    pub sent_copy: Vec<u8>,
    /// The sender of the envelope.
    pub from: String,
    /// Everyone who gets it, each once.
    pub recipients: Vec<String>,
}

impl fmt::Debug for Built {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Built({} bytes)", self.wire.len())
    }
}

/// An id of a conversation in brackets, or nothing if a stranger wrote something else
/// into it.
fn bracketed(id: &str) -> Option<String> {
    let bare = id.trim_start_matches('<').trim_end_matches('>');
    let usable = !bare.is_empty()
        && bare
            .chars()
            .all(|c| c.is_ascii_graphic() && c != '<' && c != '>');
    usable.then(|| format!("<{bare}>"))
}

fn headers(outgoing: &Outgoing<'_>) -> Result<MessageBuilder, BuildError> {
    let draft = outgoing.draft;
    let mut mail = Message::builder()
        .from(named(outgoing.sender_name, &draft.from)?)
        .date(outgoing.date)
        .message_id(Some(outgoing.message_id.to_owned()));
    for to in all_named(&draft.to)? {
        mail = mail.to(to);
    }
    for cc in all_named(&draft.cc)? {
        mail = mail.cc(cc);
    }
    let subject = clean_subject(&draft.subject);
    if !subject.is_empty() {
        mail = mail.subject(subject);
    }
    if let Some(id) = draft.thread.in_reply_to.as_deref().and_then(bracketed) {
        mail = mail.in_reply_to(id);
    }
    let references = draft.thread.references.iter();
    let references: Vec<String> = references.filter_map(|id| bracketed(id)).collect();
    if !references.is_empty() {
        mail = mail.references(references.join(" "));
    }
    Ok(mail)
}

/// Who the envelope names: the sender, and everyone who gets it, each once.
pub(super) fn envelope(draft: &Draft) -> Result<(Address, Vec<Address>), BuildError> {
    Ok((wire_address(&draft.from)?, recipients(draft)?))
}

fn recipients(draft: &Draft) -> Result<Vec<Address>, BuildError> {
    let mut all = Vec::new();
    for mailbox in draft.to.iter().chain(&draft.cc).chain(&draft.bcc) {
        let address = wire_address(mailbox.address())?;
        if !all.contains(&address) {
            all.push(address);
        }
    }
    Ok(all)
}

/// The `Bcc` line in front of the finished bytes, so that the copy is otherwise the very
/// mail that was sent.
pub(super) fn with_blind_copies(draft: &Draft, wire: &[u8]) -> Result<Vec<u8>, BuildError> {
    let blind = all_named(&draft.bcc)?;
    if blind.is_empty() {
        return Ok(wire.to_vec());
    }
    let mut line = Headers::new();
    line.set(Bcc::from(
        blind.into_iter().collect::<lettre::message::Mailboxes>(),
    ));
    let mut copy = line.to_string().into_bytes();
    copy.extend_from_slice(wire);
    Ok(copy)
}

/// The draft as the server keeps it: with its `Bcc`, and without the recipients that are
/// not addresses yet. It may have none at all.
pub(super) fn draft_copy(outgoing: &Outgoing<'_>) -> Result<Vec<u8>, BuildError> {
    let mut draft = outgoing.draft.clone();
    for list in [&mut draft.to, &mut draft.cc, &mut draft.bcc] {
        list.retain(|one| wire_address(one.address()).is_ok());
    }
    let from = wire_address(&draft.from)?;
    // Never sent: lettre builds no mail without someone it could go to.
    let envelope = Envelope::new(Some(from.clone()), vec![from]);
    let envelope = envelope.map_err(|_| BuildError::Message)?;
    let kept = Outgoing {
        draft: &draft,
        ..*outgoing
    };
    let wire = written(&kept, envelope)?;
    with_blind_copies(&draft, &wire)
}

fn written(outgoing: &Outgoing<'_>, envelope: Envelope) -> Result<Vec<u8>, BuildError> {
    // Set here, or lettre would look for recipients in the headers, where blind ones are not.
    let mail = headers(outgoing)?.envelope(envelope);
    let content = content(&outgoing.draft.text, outgoing.files).ok_or(BuildError::Message)?;
    let mail = match content {
        Content::One(part) => mail.singlepart(part),
        Content::Several(parts) => mail.multipart(parts),
    };
    Ok(mail.map_err(|_| BuildError::Message)?.formatted())
}

/// Builds the mail.
///
/// # Errors
///
/// If there is no recipient or an address cannot be written into a mail.
pub fn build_mail(outgoing: &Outgoing<'_>) -> Result<Built, BuildError> {
    let draft = outgoing.draft;
    let (from, to) = envelope(draft)?;
    let envelope =
        Envelope::new(Some(from.clone()), to.clone()).map_err(|_| BuildError::NoRecipient)?;
    let wire = written(outgoing, envelope)?;
    Ok(Built {
        sent_copy: with_blind_copies(draft, &wire)?,
        wire,
        from: from.to_string(),
        recipients: to.iter().map(ToString::to_string).collect(),
    })
}
