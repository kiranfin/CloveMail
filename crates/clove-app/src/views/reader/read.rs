//! Reads one mail from the database and makes it ready to be drawn, away from the window
//! thread.

use std::path::Path;

use clove_core::{
    mail::{Attachment, Body, InlinePicture, Mailbox, Message, MessageKey},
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
}

/// What the database has of a mail.
pub(super) enum Found {
    /// It was deleted meanwhile.
    Gone,
    /// Only its header is there.
    Unloaded,
    Ready(Box<Letter>),
}

fn letter(mail: Message, body: Body, files: Vec<Attachment>) -> Letter {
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
    }
}

pub(super) fn read(database: &Path, key: MessageKey) -> clove_store::Result<Found> {
    let store = MailStore::open(database)?;
    let Some(mail) = store.message(key)? else {
        return Ok(Found::Gone);
    };
    Ok(match store.body(key)? {
        Some(body) => Found::Ready(Box::new(letter(mail, body, store.attachments(key)?))),
        None => Found::Unloaded,
    })
}
