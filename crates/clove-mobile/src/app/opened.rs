//! The mail that is read: taken from the database, fetched first where only its header is
//! there, and marked as read.

use std::path::Path;

use clove_core::{
    glance::{Situation, glance},
    mail::{AccountId, Action, Mailbox, MessageKey},
    mail_html,
};
use clove_store::MailStore;
use clove_sync::{ConnectError, SyncError};
use gpui_kit::{AppContext as _, Context};

use super::Phone;

/// A mail ready to be drawn.
pub(super) struct Letter {
    pub(super) account: AccountId,
    pub(super) from: Mailbox,
    pub(super) subject: String,
    pub(super) received: i64,
    pub(super) paragraphs: Vec<String>,
    /// The sentences that matter most.
    pub(super) glance: Vec<String>,
    pub(super) files: Vec<String>,
    /// Whether it holds pictures from the web, which stay blocked.
    pub(super) blocked: bool,
}

/// How far the mail is.
pub(super) enum State {
    Loading,
    Ready(Box<Letter>),
    Failed(SyncError),
    Gone,
}

/// The mail on the page of the reader.
pub(super) struct Opened {
    pub(super) key: i64,
    pub(super) state: State,
}

/// What the database has of a mail.
enum Found {
    Gone,
    Unloaded(AccountId),
    /// With whether it had to be marked as read.
    Ready(Box<Letter>, bool),
}

/// Reads the mail and marks it as read once its text is there.
fn read(database: &Path, key: MessageKey) -> clove_store::Result<Found> {
    let mut store = MailStore::open(database)?;
    let Some(mail) = store.message(key)? else {
        return Ok(Found::Gone);
    };
    let Some(body) = store.body(key)? else {
        return Ok(Found::Unloaded(mail.account));
    };
    let document = mail_html::document(body.text.as_deref(), body.html.as_deref());
    let sentences = if store.without_glance(key)? {
        Vec::new()
    } else {
        glance(&document, Situation::of(&mail.envelope))
    };
    let files = store.attachments(key)?;
    let text = document.text();
    let letter = Letter {
        account: mail.account,
        from: mail.envelope.from,
        subject: mail.envelope.subject,
        received: mail.envelope.received,
        paragraphs: text
            .split('\n')
            .map(str::trim_end)
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect(),
        glance: sentences.into_iter().map(|one| one.text).collect(),
        files: files.into_iter().map(|file| file.name).collect(),
        blocked: document.remote_pictures > 0,
    };
    let unseen = !mail.flags.seen;
    if unseen {
        store.apply(key, Action::SetSeen(true))?;
    }
    Ok(Found::Ready(Box::new(letter), unseen))
}

impl Phone {
    /// Shows the mail `key`, fetching its text first if needed.
    pub(super) fn open_mail(&mut self, key: i64, cx: &mut Context<Self>) {
        self.opened = Some(Opened {
            key,
            state: State::Loading,
        });
        let database = self.device.database.clone();
        let servers = self.book.servers();
        cx.spawn(async move |this, cx| {
            let wanted = MessageKey(key);
            let look = |database: std::path::PathBuf| {
                cx.background_spawn(async move { read(&database, wanted) })
            };
            let mut found = look(database.clone()).await;
            if let Ok(Found::Unloaded(account)) = found {
                let loaded = servers.load(account, wanted).await;
                // No answer comes where the fetching is gone.
                let loaded = loaded.unwrap_or(Err(SyncError::Connect(ConnectError::Lost)));
                if let Err(error) = loaded {
                    let _ = this.update(cx, |this, cx| this.show(key, State::Failed(error), cx));
                    return;
                }
                found = look(database).await;
            }
            let _ = this.update(cx, |this, cx| {
                let state = match found {
                    Ok(Found::Ready(letter, marked)) => {
                        if marked {
                            this.book.servers().push(letter.account);
                            this.refresh(cx);
                        }
                        State::Ready(letter)
                    }
                    Ok(Found::Gone) => State::Gone,
                    Ok(Found::Unloaded(_)) => State::Failed(SyncError::Gone),
                    Err(error) => {
                        tracing::warn!(%error, "the mail cannot be read");
                        State::Failed(SyncError::Database)
                    }
                };
                this.show(key, state, cx);
            });
        })
        .detach();
    }

    /// Takes in what became of the mail, unless another one is read by now.
    fn show(&mut self, key: i64, state: State, cx: &mut Context<Self>) {
        if let Some(opened) = self.opened.as_mut().filter(|opened| opened.key == key) {
            opened.state = state;
            cx.notify();
        }
    }
}
