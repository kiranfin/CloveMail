//! The first page: the few mails that matter and why, the codes to sign in that just came,
//! and what else is new and can wait.

mod act;
mod draw;
mod lines;
mod side;
mod snooze;
mod states;
mod why;
pub(super) mod words;

use std::{collections::HashMap, path::PathBuf, sync::Arc, time::Duration};

use clove_core::{
    kinds::Kind,
    mail::{Account, AccountId, MessageKey},
    today::LISTED,
};
use clove_store::{MailStore, Task, Today};
use clove_sync::SyncState;
use gpui_kit::{
    AnyElement, AppContext as _, Context, EventEmitter, FocusHandle, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, ScrollHandle, Styled as _, Window,
    base::TestSupportExt as _, div, px,
};
use jiff::tz::TimeZone;

pub(in crate::views) use draw::local;
pub(super) use side::{kind_glyph, kind_name};
pub(super) use states::broken_screen;

use crate::{
    accounts::{AccountBook, Broken},
    clock::Clock,
    components::OpenMenu,
    theme,
    views::inbox::FolderPlace,
};

/// How often the page looks again, since codes get old, days change and mails are judged in
/// the background.
const LOOK: Duration = Duration::from_secs(5);
/// The least time between two reads.
const PAUSE: Duration = Duration::from_millis(500);

/// What the page asks the window for.
pub(crate) enum Asked {
    /// Show this mail.
    Read(MessageKey),
    /// Answer it.
    Reply(MessageKey),
    /// List these mails of one kind.
    Waiting(Kind, Arc<[MessageKey]>),
    /// Ask for the day this mail comes back on.
    Day(MessageKey),
    /// Show this sent mail in its folder.
    Sent(FolderPlace, MessageKey),
    /// A mail was put aside or brought back.
    Aside,
}

/// How far the reading is.
enum Load {
    Waiting,
    Ready(Today),
    Failed,
}

/// Whether the page is being read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reading {
    Idle,
    Running,
    /// Something changed while reading.
    Stale,
}

/// A line that just left the page and still folds away.
struct Folding {
    task: Task,
    /// Where it was among the lines.
    at: usize,
    open: bool,
    /// Tells one folding from the next.
    number: u64,
}

/// The start page.
pub(crate) struct StartPage {
    database: PathBuf,
    clock: Clock,
    accounts: Vec<Account>,
    states: HashMap<AccountId, SyncState>,
    broken: Option<Broken>,
    load: Load,
    /// The minute the page was last drawn for, so that ages move on.
    minute: i64,
    /// The line that is open, where the user chose one.
    open: Option<MessageKey>,
    /// Every line is listed.
    all: bool,
    /// What was done last with a mail, while that can be taken back.
    offered: Option<(MessageKey, act::Done)>,
    /// Counts the offers, so that the end of an old one leaves a newer one.
    offers: u64,
    /// How many changes the user made, so that a read from before one is not taken.
    changes: u64,
    not_saved: bool,
    folding: Option<Folding>,
    /// How many lines have folded.
    folds: u64,
    /// The menu of times to put a mail aside until, while it is open.
    menu: Option<OpenMenu>,
    /// The card that says why a mail is here, while it is open.
    why: Option<why::Why>,
    reading: Reading,
    scroll: ScrollHandle,
    focus: FocusHandle,
}

impl EventEmitter<Asked> for StartPage {}

impl StartPage {
    pub(crate) fn new(database: PathBuf, cx: &mut Context<Self>) -> Self {
        cx.spawn(async move |page, cx| {
            loop {
                cx.background_executor().timer(LOOK).await;
                // The window is closing if the page is gone.
                if page.update(cx, Self::refresh).is_err() {
                    break;
                }
            }
        })
        .detach();
        Self {
            database,
            clock: Clock::start(cx),
            accounts: Vec::new(),
            states: HashMap::new(),
            broken: None,
            load: Load::Waiting,
            minute: 0,
            open: None,
            all: false,
            offered: None,
            offers: 0,
            changes: 0,
            not_saved: false,
            folding: None,
            folds: 0,
            menu: None,
            why: None,
            reading: Reading::Idle,
            scroll: ScrollHandle::new(),
            focus: cx.focus_handle().tab_stop(true),
        }
    }

    /// Takes over the addresses and what the sync says, and looks again.
    pub(crate) fn follow(&mut self, book: &AccountBook, cx: &mut Context<Self>) {
        self.accounts = book.accounts().to_vec();
        self.broken = book.broken();
        let states = self.accounts.iter();
        self.states = states
            .filter_map(|account| Some((account.id, book.state(account.id)?)))
            .collect();
        self.refresh(cx);
        cx.notify();
    }

    /// Reads anew, at once or right after the read that is under way.
    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.broken.is_some() {
            return;
        }
        if self.reading != Reading::Idle {
            self.reading = Reading::Stale;
            return;
        }
        self.reading = Reading::Running;
        let (database, changes) = (self.database.clone(), self.changes);
        let now = self.clock.now(cx);
        cx.spawn(async move |page, cx| {
            let found = cx
                .background_spawn(async move {
                    MailStore::open(&database)?.today(now, &TimeZone::system())
                })
                .await;
            // The window is closing if the page is gone.
            let taken = page.update(cx, |this, cx| {
                if this.changes == changes {
                    this.take(found, cx);
                } else {
                    this.reading = Reading::Stale;
                }
            });
            if taken.is_err() {
                return;
            }
            cx.background_executor().timer(PAUSE).await;
            let _ = page.update(cx, |this, cx| {
                let stale = this.reading == Reading::Stale;
                this.reading = Reading::Idle;
                if stale {
                    this.refresh(cx);
                }
            });
        })
        .detach();
    }

    fn take(&mut self, found: clove_store::Result<Today>, cx: &mut Context<Self>) {
        let minute = self.clock.now(cx) / 60;
        match found {
            Ok(today) => {
                let same = matches!(&self.load, Load::Ready(before) if *before == today);
                if same && minute == self.minute {
                    return;
                }
                self.load = Load::Ready(today);
            }
            Err(error) => {
                tracing::warn!(%error, "the start page cannot be read");
                // What was read before stays on screen.
                if !matches!(self.load, Load::Ready(_)) {
                    self.load = Load::Failed;
                }
            }
        }
        self.minute = minute;
        cx.notify();
    }

    /// The lines that are listed right now.
    fn listed(&self) -> &[Task] {
        let Load::Ready(today) = &self.load else {
            return &[];
        };
        let most = if self.all { today.tasks.len() } else { LISTED };
        &today.tasks[..most.min(today.tasks.len())]
    }

    /// The open line: the chosen one, or else the first.
    fn open_line(&self) -> Option<MessageKey> {
        let listed = self.listed();
        let chosen = listed.iter().find(|task| Some(task.key) == self.open);
        chosen.or_else(|| listed.first()).map(|task| task.key)
    }

    /// The picture, the list and the column beside it.
    fn page(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (AnyElement, Option<AnyElement>) {
        match &self.load {
            Load::Ready(today) if !self.accounts.is_empty() && self.broken.is_none() => {
                (self.content(today, window, cx), self.side(today, cx))
            }
            _ => (self.instead(cx), None),
        }
    }
}

impl Render for StartPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (content, side) = self.page(window, cx);
        // Without a line to mark, a ring shows where the keyboard is. A click needs none.
        let ringed = self.listed().is_empty()
            && self.focus.is_focused(window)
            && window.last_input_was_keyboard();
        let theme = theme::current(cx);
        let ring = ringed.then(|| {
            div()
                .id("start-ring")
                .test_support()
                .absolute()
                .inset_0()
                .rounded(px(theme.radii.panel))
                .border_1()
                .border_color(theme.colors.accent)
        });
        let main = div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(px(theme.radii.panel))
            .bg(theme.colors.panel)
            .child(content);
        div()
            .id("start-page")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .test_support()
            .relative()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .gap(px(8.))
            .child(main)
            .children(side)
            .children(self.menu.as_ref().map(OpenMenu::element))
            .children(self.why_card(cx))
            .children(ring)
    }
}
