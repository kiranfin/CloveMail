//! The mail that is read: taken from the database, fetched first where only its header is
//! there, and marked as read. Also what the reader keeps about it while it is shown.

use std::{cell::Cell, path::Path, rc::Rc, sync::Arc};

use clove_core::{
    mail::{Action, MessageKey},
    mail_html::Document,
};
use clove_flow::letter::{Found, Letter, read};
use clove_store::MailStore;
use clove_sync::{ConnectError, SyncError};
use clove_ui::components::{Attached, Spot, picture_of};
use gpui_kit::{AppContext as _, Context, Image, ScrollHandle, SharedString};

use super::Phone;

/// What there is of the pictures from the web.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Web {
    Blocked,
    Fetching,
    Fetched,
}

/// A mail ready to be drawn.
pub(super) struct Shown {
    pub(super) letter: Letter,
    pub(super) document: Rc<Document>,
    pub(super) attached: Rc<Attached>,
    pub(super) web: Web,
}

impl Shown {
    fn new(mut letter: Letter) -> Self {
        Self {
            document: Rc::new(std::mem::take(&mut letter.document)),
            attached: Rc::new(std::mem::take(&mut letter.attached)),
            letter,
            web: Web::Blocked,
        }
    }
}

/// How far the mail is.
pub(super) enum State {
    Loading,
    Ready(Box<Shown>),
    Failed(SyncError),
    Gone,
}

/// What a tap or a resting finger in the mail brought up.
pub(super) enum Asked {
    Link(String),
    Paragraph(SharedString),
    Picture(Arc<Image>),
    /// A file of a kind that is not opened, by its part.
    File(u32),
}

/// The sentence of the card above that was asked for.
pub(super) struct Jump {
    pub(super) spot: Spot,
    /// Set until it was brought into view.
    pub(super) pending: Rc<Cell<bool>>,
    /// Tells one tap from the next, so that an earlier one cannot end a later mark.
    pub(super) number: u64,
}

/// The mail on the page of the reader.
pub(super) struct Opened {
    pub(super) key: i64,
    pub(super) state: State,
    /// Keeps the light paper in a dark scheme.
    pub(super) light: bool,
    pub(super) asked: Option<Asked>,
    pub(super) jump: Option<Jump>,
    /// Which match of the words looked for is stepped to, and whether it has to be brought
    /// into view.
    pub(super) found: (usize, Rc<Cell<bool>>),
    pub(super) scroll: ScrollHandle,
}

impl Opened {
    fn new(key: i64) -> Self {
        Self {
            key,
            state: State::Loading,
            light: false,
            asked: None,
            jump: None,
            found: (0, Rc::default()),
            scroll: ScrollHandle::new(),
        }
    }
}

/// Reads the mail and marks it as read once its text is there. Says whether it had to.
fn read_and_mark(database: &Path, key: MessageKey) -> clove_store::Result<(Found, bool)> {
    let found = read(database, key)?;
    let unseen = matches!(&found, Found::Ready(letter) if !letter.seen);
    if unseen {
        MailStore::open(database)?.apply(key, Action::SetSeen(true))?;
    }
    Ok((found, unseen))
}

impl Phone {
    /// Shows the mail `key`, fetching its text first if needed.
    pub(super) fn open_mail(&mut self, key: i64, cx: &mut Context<Self>) {
        self.opened = Some(Opened::new(key));
        let database = self.device.database.clone();
        let servers = self.book.servers();
        cx.spawn(async move |this, cx| {
            let wanted = MessageKey(key);
            let look = |database: std::path::PathBuf| {
                cx.background_spawn(async move { read_and_mark(&database, wanted) })
            };
            let mut found = look(database.clone()).await;
            if let Ok((Found::Unloaded(account), _)) = found {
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
                    Ok((Found::Ready(letter), marked)) => {
                        if marked {
                            this.book.servers().push(letter.account);
                            this.refresh(cx);
                        }
                        State::Ready(Box::new(Shown::new(*letter)))
                    }
                    Ok((Found::Gone, _)) => State::Gone,
                    Ok((Found::Unloaded(_), _)) => State::Failed(SyncError::Gone),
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

    /// The mail that is read, once it is there.
    pub(super) fn shown(&self) -> Option<&Shown> {
        match &self.opened.as_ref()?.state {
            State::Ready(shown) => Some(shown),
            _ => None,
        }
    }

    fn shown_mut(&mut self, key: i64) -> Option<&mut Shown> {
        match &mut self
            .opened
            .as_mut()
            .filter(|opened| opened.key == key)?
            .state
        {
            State::Ready(shown) => Some(shown),
            _ => None,
        }
    }

    /// Fetches the pictures from the web, which the user asked for.
    pub(super) fn load_pictures(&mut self, cx: &mut Context<Self>) {
        let Some(key) = self.opened.as_ref().map(|opened| opened.key) else {
            return;
        };
        let Some(shown) = self.shown_mut(key) else {
            return;
        };
        // Nothing of a mail in the spam folder is ever fetched.
        if shown.letter.spam_folder || shown.web != Web::Blocked {
            return;
        }
        shown.web = Web::Fetching;
        let addresses = shown.document.remote_sources();
        let servers = self.book.servers();
        cx.spawn(async move |this, cx| {
            let arrived = cx.background_spawn(async move { servers.pictures(&addresses) });
            let arrived = arrived.await;
            let _ = this.update(cx, |this, cx| {
                let Some(shown) = this.shown_mut(key) else {
                    return;
                };
                let pictures = arrived.into_iter();
                let pictures =
                    pictures.filter_map(|(address, data)| Some((address, picture_of(&data)?)));
                Rc::make_mut(&mut shown.attached).extend(pictures);
                shown.web = Web::Fetched;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}
