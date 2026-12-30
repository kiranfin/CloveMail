//! The mails on their way out as the window knows them: it looks at the outbox while one
//! moves, says what happened and lets the user take a mail back or try it again.

use std::{
    collections::HashSet,
    time::{Duration, Instant},
};

use clove_core::compose::{DraftId, Event, State};
use clove_store::{LeavingMail, MailStore};
use gpui_kit::{AnyElement, App, Context, IntoElement as _, Window};

use super::{Page, Shell, quit::Quit};
use crate::{
    components::{ActionButton, ButtonKind, toast},
    strings,
};

/// How often the outbox is looked at while a mail waits or is sent.
const WHILE_MOVING: Duration = Duration::from_millis(500);
/// The same while only the sent folder is still to be looked at.
const WHILE_FILING: Duration = Duration::from_secs(3);

/// The time of day in seconds since 1970, read once and counted on by the executor, so that
/// a test moves it.
#[derive(Clone, Copy)]
pub(crate) struct Clock {
    seconds: i64,
    started: Instant,
}

impl Clock {
    pub(super) fn start(cx: &App) -> Self {
        Self {
            seconds: jiff::Timestamp::now().as_second(),
            started: cx.background_executor().now(),
        }
    }

    pub(crate) fn now(self, cx: &App) -> i64 {
        let passed = cx.background_executor().now() - self.started;
        self.seconds + i64::try_from(passed.as_secs()).unwrap_or_default()
    }
}

/// What the shell keeps about sending.
pub(super) struct Outbox {
    pub(super) clock: Clock,
    /// The outbox as it was last read, `None` if it cannot be.
    pub(super) mails: Option<Vec<LeavingMail>>,
    /// Failures the user has been shown on the outbox page.
    seen: HashSet<DraftId>,
    /// Recipients a server did not take, until the user closes the word about them.
    refused: Vec<String>,
    /// Mails became drafts again when the app started.
    pub(super) recovered: bool,
    /// A look at the outbox is planned.
    watching: bool,
}

impl Outbox {
    pub(super) fn new(recovered: bool, cx: &App) -> Self {
        Self {
            clock: Clock::start(cx),
            mails: Some(Vec::new()),
            seen: HashSet::new(),
            refused: Vec::new(),
            recovered,
            watching: false,
        }
    }

    /// The mails that have not gone out.
    pub(super) fn pending(&self) -> impl Iterator<Item = &LeavingMail> {
        let all = self.mails.iter().flatten();
        all.filter(|mail| mail.state != State::Sent)
    }

    /// When to look again, `None` while nothing moves by itself.
    fn next_look(&self) -> Option<Duration> {
        let mails = self.mails.as_deref().unwrap_or_default();
        let moving = |mail: &LeavingMail| {
            matches!(mail.state, State::Waiting { .. } | State::Sending { .. })
        };
        if mails.iter().any(moving) {
            return Some(WHILE_MOVING);
        }
        let filing = mails
            .iter()
            .any(|mail| matches!(mail.state, State::Sent | State::Unknown) && !mail.settled);
        filing.then_some(WHILE_FILING)
    }
}

/// Whether the mail stopped and the user has to decide.
fn stopped(mail: &LeavingMail) -> bool {
    match mail.state {
        State::Failed(_) => true,
        State::Unknown => mail.settled,
        _ => false,
    }
}

impl Shell {
    /// Reads the outbox, takes in what changed and plans the next look.
    pub(super) fn look_at_outbox(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let read = MailStore::open(&self.database).and_then(|store| store.leaving_mails());
        let read = read.inspect_err(|error| tracing::warn!(%error, "the outbox cannot be read"));
        let before = self.outbox.mails.take().unwrap_or_default();
        self.outbox.mails = read.ok();
        self.note_sent(&before, cx);
        self.note_stopped();
        self.go_on_quitting(window, cx);
        self.plan_look(window, cx);
        cx.notify();
    }

    fn plan_look(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(wait) = self.outbox.next_look().filter(|_| !self.outbox.watching) else {
            return;
        };
        self.outbox.watching = true;
        cx.spawn_in(window, async move |shell, cx| {
            cx.background_executor().timer(wait).await;
            // The window is closing if the shell is gone.
            let _ = shell.update_in(cx, |this, window, cx| {
                this.outbox.watching = false;
                this.look_at_outbox(window, cx);
            });
        })
        .detach();
    }

    /// Says that a mail went out, and clears away what has been filed.
    fn note_sent(&mut self, before: &[LeavingMail], cx: &mut Context<Self>) {
        let mails = self.outbox.mails.clone().unwrap_or_default();
        for mail in mails.iter().filter(|mail| mail.state == State::Sent) {
            let was = before.iter().find(|one| one.id == mail.id);
            if was.is_none_or(|one| one.state != State::Sent) {
                if !mail.refused.is_empty() {
                    self.outbox.refused.clone_from(&mail.refused);
                } else if was.is_some() {
                    self.tell(strings::SENT, cx);
                }
            }
            if mail.settled {
                let gone = MailStore::open(&self.database).and_then(|mut s| s.remove_sent(mail.id));
                if let Err(error) = gone {
                    tracing::warn!(%error, "a sent mail stays in the outbox");
                }
            }
        }
    }

    /// Forgets that a failure was seen once the mail moves again.
    fn note_stopped(&mut self) {
        let mails = self.outbox.mails.as_deref().unwrap_or_default();
        self.outbox
            .seen
            .retain(|id| mails.iter().any(|mail| mail.id == *id && stopped(mail)));
        if self.page == Page::Outbox && self.writing.composer().is_none() {
            let shown = mails.iter().filter(|mail| stopped(mail));
            self.outbox.seen.extend(shown.map(|mail| mail.id));
        }
    }

    pub(crate) fn show_outbox(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.page = Page::Outbox;
        self.writing.leave();
        self.look_at_outbox(window, cx);
    }

    /// Lets `event` happen to a mail. `false` if it cannot, or the database failed.
    pub(super) fn move_mail(&mut self, id: DraftId, event: Event, cx: &Context<Self>) -> bool {
        let now = self.outbox.clock.now(cx);
        let moved = MailStore::open(&self.database).and_then(|mut s| s.move_mail(id, event, now));
        moved
            .inspect_err(|error| tracing::warn!(%error, "a mail of the outbox did not move"))
            .ok()
            .flatten()
            .is_some()
    }

    /// Takes a mail back into the composer, as it was.
    pub(crate) fn take_back(&mut self, id: DraftId, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        if !self.move_mail(id, Event::Edit, cx) {
            self.tell(strings::TOO_LATE, cx);
            return;
        }
        self.look_at_outbox(window, cx);
        self.reload_drafts(cx);
        self.open_draft(id, window, cx);
    }

    /// Sends a mail at once that waits or has stopped.
    pub(crate) fn send_again(&mut self, id: DraftId, window: &mut Window, cx: &mut Context<Self>) {
        if self.move_mail(id, Event::SendNow, cx) {
            self.book.servers().send();
        }
        self.look_at_outbox(window, cx);
    }

    /// The one word about the outbox that matters most, if there is one.
    pub(super) fn outbox_toast(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.outbox.refused.is_empty() {
            let text = format!(
                "{} {}",
                strings::SENT_WITHOUT,
                self.outbox.refused.join(", ")
            );
            let close = ActionButton::new("refused-close", strings::CLOSE, ButtonKind::Secondary)
                .small()
                .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                    this.outbox.refused.clear();
                    cx.notify();
                }));
            return Some(toast("refused", text, Some(close.into_any_element()), cx));
        }
        self.leaving_toast(cx)
            .or_else(|| self.stopped_toast(cx))
            .or_else(|| self.recovered_toast(cx))
    }

    /// The countdown of the newest waiting mail with its way back, or that one is sent.
    fn leaving_toast(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let now = self.outbox.clock.now(cx);
        let waiting = self.outbox.pending().filter_map(|mail| match mail.state {
            State::Waiting { due, attempts: 0 } if due > now => Some((due, mail.id)),
            _ => None,
        });
        if let Some((due, id)) = waiting.max_by_key(|(_, id)| id.0) {
            let text = format!("{} {} s", strings::SENDS_IN, due - now);
            let undo = ActionButton::new("undo-send", strings::UNDO, ButtonKind::Secondary)
                .small()
                .on_click(cx.listener(move |this: &mut Self, _, window, cx| {
                    this.take_back(id, window, cx);
                }));
            return Some(toast("leaving", text, Some(undo.into_any_element()), cx));
        }
        let under_way = self.outbox.pending().any(|mail| {
            matches!(
                mail.state,
                State::Sending { .. } | State::Waiting { attempts: 0, .. }
            )
        });
        under_way.then(|| toast("leaving", strings::SENDING, None, cx))
    }

    fn stopped_toast(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let new = |mail: &LeavingMail| stopped(mail) && !self.outbox.seen.contains(&mail.id);
        if !self.outbox.pending().any(new) {
            return None;
        }
        let show = ActionButton::new("show-outbox", strings::SHOW, ButtonKind::Secondary)
            .small()
            .on_click(cx.listener(|this: &mut Self, _, window, cx| this.show_outbox(window, cx)));
        let show = Some(show.into_any_element());
        Some(toast("not-sent", strings::NOT_SENT, show, cx))
    }

    fn recovered_toast(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.outbox.recovered {
            return None;
        }
        let show = ActionButton::new("show-drafts", strings::SHOW, ButtonKind::Secondary)
            .small()
            .on_click(cx.listener(|this: &mut Self, _, _, cx| {
                this.outbox.recovered = false;
                this.show_drafts(None, cx);
            }));
        let show = Some(show.into_any_element());
        Some(toast("recovered", strings::BACK_IN_DRAFTS, show, cx))
    }

    /// Whether a quit that waits for the server is under way.
    pub(super) fn quitting_for(&self) -> Option<&[DraftId]> {
        match &self.quit {
            Some((Quit::Sending(ids), _)) => Some(ids),
            _ => None,
        }
    }
}
