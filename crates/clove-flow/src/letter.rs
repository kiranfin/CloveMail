//! Reads one mail from the database and makes it ready to be drawn. It takes a while for a
//! long one, so it is not for the window thread.

use std::path::Path;

use clove_core::{
    glance::{Sentence, Situation, glance},
    mail::{
        AccountId, Attachment, Body, Envelope, FolderRole, InlinePicture, Mailbox, Message,
        MessageKey,
    },
    mail_html::{self, Document},
};
use clove_store::MailStore;
use clove_ui::components::{Attached, picture_of};

/// What a mail says.
pub struct Letter {
    /// Of which address.
    pub account: AccountId,
    /// Who wrote it.
    pub from: Mailbox,
    /// How many others it was sent to.
    pub others: usize,
    /// What it is about.
    pub subject: String,
    /// When it came, in seconds since 1970.
    pub received: i64,
    /// Whether its flag says that it was read.
    pub seen: bool,
    /// Whether it lies in a spam folder, where nothing in it may be followed.
    pub spam_folder: bool,
    /// What it says, as blocks to draw.
    pub document: Document,
    /// The HTML as it was sent, `None` for a mail of plain text.
    pub html: Option<String>,
    /// The pictures it brought along.
    pub pictures: Vec<InlinePicture>,
    /// Those of them that can be shown.
    pub attached: Attached,
    /// Its files.
    pub files: Vec<Attachment>,
    /// The sentences that matter most, to stand above the mail.
    pub glance: Vec<Sentence>,
}

/// What the database has of a mail.
pub enum Found {
    /// It was deleted meanwhile.
    Gone,
    /// Only its header is there.
    Unloaded(AccountId),
    /// All of it is there.
    Ready(Box<Letter>),
}

/// The spam filter is left out: what it says can change while the mail is open, so the page
/// asks it each time.
fn sentences(document: &Document, envelope: &Envelope, silent: bool) -> Vec<Sentence> {
    if silent {
        return Vec::new();
    }
    glance(document, Situation::of(envelope))
}

fn letter(mail: Message, body: Body, files: Vec<Attachment>, silent: bool) -> Letter {
    let html = body.html.filter(|html| !html.trim().is_empty());
    let document = mail_html::document(body.text.as_deref(), html.as_deref());
    let attached = body.pictures.iter();
    let attached = attached
        .filter_map(|picture| Some((picture.id.clone(), picture_of(&picture.data)?)))
        .collect();
    let envelope = mail.envelope;
    let glance = sentences(&document, &envelope, silent);
    Letter {
        account: mail.account,
        others: (envelope.to.len() + envelope.cc.len()).saturating_sub(1),
        from: envelope.from,
        subject: envelope.subject,
        received: envelope.received,
        seen: mail.flags.seen,
        spam_folder: false,
        document,
        html,
        pictures: body.pictures,
        attached,
        files,
        glance,
    }
}

/// The mail `key` as the database in `database` has it.
///
/// # Errors
///
/// If the database fails.
pub fn read(database: &Path, key: MessageKey) -> clove_store::Result<Found> {
    let store = MailStore::open(database)?;
    let Some(mail) = store.message(key)? else {
        return Ok(Found::Gone);
    };
    let Some(body) = store.body(key)? else {
        return Ok(Found::Unloaded(mail.account));
    };
    let files = store.attachments(key)?;
    let silent = store.without_glance(key)?;
    let spam_folder = store
        .folders(mail.account)?
        .iter()
        .any(|folder| folder.id == mail.folder && folder.role == Some(FolderRole::Spam));
    let mut read = letter(mail, body, files, silent || spam_folder);
    read.spam_folder = spam_folder;
    Ok(Found::Ready(Box::new(read)))
}
