//! Reads a draft that only the server has from the database, away from the window thread.

use std::path::Path;

use clove_core::{mail::MessageKey, mail_html};
use clove_store::MailStore;

use super::preview::Letter;
use crate::components::picture_of;

/// What the database has of it.
pub(super) enum Found {
    /// It was deleted meanwhile.
    Gone,
    /// Only its header is there.
    Unloaded,
    Ready(Box<Letter>),
}

pub(super) fn read(database: &Path, key: MessageKey) -> clove_store::Result<Found> {
    let store = MailStore::open(database)?;
    let Some(mail) = store.message(key)? else {
        return Ok(Found::Gone);
    };
    let Some(body) = store.body(key)? else {
        return Ok(Found::Unloaded);
    };
    let html = body.html.filter(|html| !html.trim().is_empty());
    let document = mail_html::document(body.text.as_deref(), html.as_deref());
    let attached = body.pictures.iter();
    let attached = attached
        .filter_map(|picture| Some((picture.id.clone(), picture_of(&picture.data)?)))
        .collect();
    let files = store.attachments(key)?;
    let envelope = mail.envelope;
    Ok(Found::Ready(Box::new(Letter {
        subject: envelope.subject,
        to: envelope.to,
        cc: envelope.cc,
        bcc: Vec::new(),
        files: files
            .into_iter()
            .map(|file| (file.name, file.size))
            .collect(),
        document,
        attached,
        plain: html.is_none(),
    })))
}
