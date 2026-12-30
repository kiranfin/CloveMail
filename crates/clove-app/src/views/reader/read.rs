//! Reads one mail from the database and makes it ready to be drawn, away from the window
//! thread.

use std::path::Path;

use clove_core::{
    glance::{Sentence, Situation, glance},
    mail::{Attachment, Body, Checks, Envelope, InlinePicture, Mailbox, Message, MessageKey},
    mail_html::{self, Document},
};
use clove_store::MailStore;

use crate::components::{Attached, picture_of};

/// What a mail says.
pub(super) struct Letter {
    pub(super) from: Mailbox,
    /// How many others it was sent to.
    pub(super) others: usize,
    pub(super) subject: String,
    pub(super) received: i64,
    pub(super) document: Document,
    /// The HTML as it was sent, `None` for a mail of plain text.
    pub(super) html: Option<String>,
    pub(super) pictures: Vec<InlinePicture>,
    pub(super) attached: Attached,
    pub(super) files: Vec<Attachment>,
    /// The sentences that matter most, to stand above the mail.
    pub(super) glance: Vec<Sentence>,
}

/// What the database has of a mail.
pub(super) enum Found {
    /// It was deleted meanwhile.
    Gone,
    /// Only its header is there.
    Unloaded,
    Ready(Box<Letter>),
}

/// The spam filter is left out: what it says can change while the mail is open, so the page
/// asks it each time.
fn sentences(document: &Document, envelope: &Envelope, silent: bool) -> Vec<Sentence> {
    if silent {
        return Vec::new();
    }
    let situation = Situation {
        newsletter: envelope.list.is_some() || envelope.bulk,
        forged: envelope.checks == Checks::Forged,
        ..Situation::default()
    };
    glance(document, situation)
}

fn letter(mail: Message, body: Body, files: Vec<Attachment>, silent: bool) -> Letter {
    let html = body.html.filter(|html| !html.trim().is_empty());
    let document = match &html {
        Some(html) => mail_html::parse(html),
        None => mail_html::from_plain(body.text.as_deref().unwrap_or_default()),
    };
    let attached = body.pictures.iter();
    let attached = attached
        .filter_map(|picture| Some((picture.id.clone(), picture_of(&picture.data)?)))
        .collect();
    let envelope = mail.envelope;
    let glance = sentences(&document, &envelope, silent);
    Letter {
        others: (envelope.to.len() + envelope.cc.len()).saturating_sub(1),
        from: envelope.from,
        subject: envelope.subject,
        received: envelope.received,
        document,
        html,
        pictures: body.pictures,
        attached,
        files,
        glance,
    }
}

pub(super) fn read(database: &Path, key: MessageKey) -> clove_store::Result<Found> {
    let store = MailStore::open(database)?;
    let Some(mail) = store.message(key)? else {
        return Ok(Found::Gone);
    };
    let Some(body) = store.body(key)? else {
        return Ok(Found::Unloaded);
    };
    let files = store.attachments(key)?;
    let silent = store.without_glance(key)?;
    Ok(Found::Ready(Box::new(letter(mail, body, files, silent))))
}
