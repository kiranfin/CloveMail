//! The reader beside the list: the picked mail, fetched first if only its header is there.
//! Pictures from the web stay blocked until the click that asks for them.

mod files;
mod find;
mod glance;
mod keys;
mod links;
mod original;
mod page;
mod read;

use std::{path::PathBuf, rc::Rc, sync::Arc};

use clove_core::mail::{Account, MessageKey};
use clove_sync::{ConnectError, SyncError};
use files::Saving;
use gpui_kit::{
    AppContext as _, AsyncApp, Context, EventEmitter, FocusHandle, ScrollHandle, WeakEntity,
};

pub(crate) use original::forget_opened;
use read::{Found, Letter, read};

use crate::{
    components::{Attached, Finding, OpenMenu, picture_of},
    services::Servers,
    strings,
};

/// What there is of the pictures from the web.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Web {
    Blocked,
    Fetching,
    Fetched,
}

/// A mail on screen.
struct Opened {
    letter: Letter,
    document: Rc<clove_core::mail_html::Document>,
    attached: Rc<Attached>,
    web: Web,
}

impl Opened {
    fn new(mut letter: Letter) -> Self {
        Self {
            document: Rc::new(std::mem::take(&mut letter.document)),
            attached: Rc::new(std::mem::take(&mut letter.attached)),
            letter,
            web: Web::Blocked,
        }
    }
}

enum State {
    Nothing,
    Loading,
    Failed(strings::Text),
    Ready(Box<Opened>),
}

/// The content of this mail is on screen.
pub(crate) struct Shown(pub(crate) MessageKey);

impl EventEmitter<Shown> for Reader {}

/// The user wants a rule for mails like the shown one.
pub(crate) struct RuleAsked(pub(crate) MessageKey);

impl EventEmitter<RuleAsked> for Reader {}

/// What the spam filter has to say about the shown mail.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum SpamState {
    /// Nothing.
    #[default]
    Clean,
    /// It looks like spam.
    Marked,
    /// It lies in a spam folder, where nothing in it can be followed.
    Folder,
}

/// The user says the shown mail is no spam.
pub(crate) struct SpamAsked(pub(crate) MessageKey);

impl EventEmitter<SpamAsked> for Reader {}

/// The place where the picked mail is read.
pub(crate) struct Reader {
    database: PathBuf,
    servers: Arc<dyn Servers>,
    /// The picked mail and the address it came to.
    shown: Option<(MessageKey, Account)>,
    spam: SpamState,
    /// The open mail is shown on light paper although the scheme is dark.
    light: bool,
    state: State,
    /// Counts what was asked for, so that a late answer cannot replace a newer mail.
    asked: u64,
    /// Something the user tried did not work.
    trouble: Option<strings::Text>,
    /// The file the user saves or saved.
    saving: Option<Saving>,
    /// What a search looks for, in the subject and in the text.
    searched: (Finding, Finding),
    /// The field that looks through the mail, while it is open.
    find: Option<find::Find>,
    /// The sentence of the card that is marked in the mail.
    jump: Option<glance::Jump>,
    /// Counts the clicks on sentences.
    jumps: u64,
    /// Moves the mail, so that a match can be brought into view.
    scroll: ScrollHandle,
    /// Where the keyboard is while the mail is scrolled with it.
    focus: FocusHandle,
    /// The menu of where the mail leads, while it is open.
    links: Option<OpenMenu>,
}

/// Why a mail could not be fetched, in words the user can act on.
pub(crate) fn reason(error: SyncError) -> strings::Text {
    match error {
        SyncError::Connect(ConnectError::Rejected) | SyncError::NoPassword => strings::MAIL_LOGIN,
        SyncError::Connect(ConnectError::Expired) => strings::LOGIN_EXPIRED,
        SyncError::Connect(ConnectError::Full) => strings::MAILBOX_FULL,
        SyncError::Connect(_) => strings::MAIL_OFFLINE,
        SyncError::DiskFull => strings::DISK_FULL,
        SyncError::Database | SyncError::Unwritable => strings::MAIL_UNREADABLE,
        SyncError::Gone => strings::MAIL_GONE,
    }
}

async fn from_database(
    database: &std::path::Path,
    key: MessageKey,
    cx: &mut AsyncApp,
) -> Result<Found, strings::Text> {
    let database = database.to_owned();
    let found = cx
        .background_spawn(async move { read(&database, key) })
        .await;
    found.map_err(|error| {
        tracing::warn!(%error, "the mail cannot be read");
        strings::MAIL_UNREADABLE
    })
}

/// Reads the mail, and has it fetched if its content is missing.
async fn open(
    reader: &WeakEntity<Reader>,
    key: MessageKey,
    cx: &mut AsyncApp,
) -> Result<State, strings::Text> {
    let Ok((database, servers, account)) = reader.read_with(cx, |this, _| {
        let account = this.shown.as_ref().map(|(_, account)| account.id);
        (this.database.clone(), Arc::clone(&this.servers), account)
    }) else {
        return Ok(State::Nothing);
    };
    let Some(account) = account else {
        return Ok(State::Nothing);
    };
    let mut found = from_database(&database, key, cx).await?;
    if matches!(found, Found::Unloaded) {
        let loaded = servers.load(account, key).await;
        // A dropped answer means the sync thread is gone.
        loaded.map_err(|_| strings::MAIL_OFFLINE)?.map_err(reason)?;
        found = from_database(&database, key, cx).await?;
    }
    match found {
        Found::Gone => Ok(State::Nothing),
        Found::Unloaded => Err(strings::MAIL_GONE),
        Found::Ready(letter) => Ok(State::Ready(Box::new(Opened::new(*letter)))),
    }
}

impl Reader {
    pub(crate) fn new(
        database: PathBuf,
        servers: Arc<dyn Servers>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            focus: cx.focus_handle(),
            links: None,
            database,
            servers,
            shown: None,
            spam: SpamState::Clean,
            light: false,
            state: State::Nothing,
            asked: 0,
            trouble: None,
            saving: None,
            searched: Default::default(),
            find: None,
            jump: None,
            jumps: 0,
            scroll: ScrollHandle::new(),
        }
    }

    /// Shows the picked mail, or nothing.
    pub(crate) fn show(
        &mut self,
        picked: Option<(MessageKey, Account, SpamState)>,
        cx: &mut Context<Self>,
    ) {
        self.spam = picked
            .as_ref()
            .map_or(SpamState::Clean, |(_, _, spam)| *spam);
        let picked = picked.map(|(key, account, _)| (key, account));
        let before = self.shown.as_ref().map(|(key, _)| *key);
        let same = before == picked.as_ref().map(|(key, _)| *key);
        self.shown = picked;
        if !same {
            self.reload(cx);
        }
        cx.notify();
    }

    /// Reads the shown mail anew.
    fn reload(&mut self, cx: &mut Context<Self>) {
        self.asked += 1;
        self.trouble = None;
        self.saving = None;
        self.find = None;
        self.light = false;
        self.jump = None;
        self.links = None;
        // A handle of its own for each mail, so that every one starts at its top.
        self.scroll = ScrollHandle::new();
        let Some((key, _)) = self.shown else {
            self.state = State::Nothing;
            return;
        };
        self.state = State::Loading;
        let asked = self.asked;
        cx.spawn(async move |reader, cx| {
            let state = open(&reader, key, cx).await;
            // The window is closing if the reader is gone; then there is nothing to do.
            let _ = reader.update(cx, |this, cx| {
                if this.asked == asked {
                    this.state = state.unwrap_or_else(State::Failed);
                    if matches!(this.state, State::Ready(_)) {
                        cx.emit(Shown(key));
                    }
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn switch_light(&mut self, cx: &mut Context<Self>) {
        self.light = !self.light;
        cx.notify();
    }

    fn ask_rule(&mut self, cx: &mut Context<Self>) {
        if let Some((key, _)) = self.shown {
            cx.emit(RuleAsked(key));
        }
    }

    fn say_no_spam(&mut self, cx: &mut Context<Self>) {
        if let Some((key, _)) = self.shown {
            cx.emit(SpamAsked(key));
        }
    }

    /// Fetches the pictures from the web, which the user asked for.
    fn load_pictures(&mut self, cx: &mut Context<Self>) {
        let State::Ready(opened) = &mut self.state else {
            return;
        };
        opened.web = Web::Fetching;
        let addresses = opened.document.remote_sources();
        let servers = Arc::clone(&self.servers);
        let asked = self.asked;
        cx.spawn(async move |reader, cx| {
            let arrived = cx.background_spawn(async move { servers.pictures(&addresses) });
            let arrived = arrived.await;
            let _ = reader.update(cx, |this, cx| this.take_pictures(asked, arrived, cx));
        })
        .detach();
        cx.notify();
    }

    fn take_pictures(
        &mut self,
        asked: u64,
        arrived: Vec<clove_sync::WebPicture>,
        cx: &mut Context<Self>,
    ) {
        let State::Ready(opened) = &mut self.state else {
            return;
        };
        if self.asked != asked {
            return;
        }
        let shown = arrived.into_iter();
        let shown = shown.filter_map(|(address, data)| Some((address, picture_of(&data)?)));
        Rc::make_mut(&mut opened.attached).extend(shown);
        opened.web = Web::Fetched;
        cx.notify();
    }

    /// Opens the mail as its sender designed it, cleaned, in the browser.
    fn open_original(&mut self, cx: &mut Context<Self>) {
        let (State::Ready(opened), Some((key, _))) = (&self.state, &self.shown) else {
            return;
        };
        let Some(html) = &opened.letter.html else {
            return;
        };
        let pictures = &opened.letter.pictures;
        match original::write_original(&self.database, *key, html, pictures) {
            Ok(file) => {
                self.trouble = None;
                cx.open_with_system(&file);
            }
            Err(error) => {
                tracing::warn!(kind = ?error.kind(), "the original cannot be written");
                self.trouble = Some(strings::ORIGINAL_FAILED);
            }
        }
        cx.notify();
    }
}
