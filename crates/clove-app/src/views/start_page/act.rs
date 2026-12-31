//! What is done from the start page, by click and by key.

use std::{sync::Arc, time::Duration};

use clove_core::{importance::Choice, kinds::Kind, mail::MessageKey};
use clove_store::{MailStore, Snooze};
use gpui_kit::{App, ClipboardItem, Context, KeyDownEvent, Window};

use super::{Asked, Folding, Load, StartPage, draw::local, words};
use crate::{components::NORMAL, strings};

/// How long the word about what was done stands.
const OFFERED: Duration = Duration::from_secs(8);

/// What was done with a mail that left the page.
pub(super) enum Done {
    Ticked,
    /// Something was said about its sender.
    Said {
        address: String,
        sender: String,
        /// What was said before.
        before: Option<Choice>,
        now: Option<Choice>,
    },
    Snoozed {
        /// What it was before.
        before: Option<Snooze>,
        until: i64,
    },
}

impl StartPage {
    /// Puts the keyboard on the list.
    pub(crate) fn take_keys(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
    }

    /// The words about what was done last, while that can be taken back, and the name of
    /// their toast.
    pub(crate) fn offered(&self, cx: &App) -> Option<(String, &'static str)> {
        let (_, done) = self.offered.as_ref()?;
        Some(match done {
            Done::Ticked => (strings::TICKED_OFF.get().to_owned(), "ticked"),
            Done::Said { sender, now, .. } => {
                let said = match now {
                    Some(Choice::Always) => strings::SAID_ALWAYS,
                    Some(Choice::Never) => strings::SAID_NEVER,
                    None => strings::SAID_NOTHING,
                };
                (
                    format!("{} {sender} {said}", strings::SAID_BEFORE),
                    "judged",
                )
            }
            Done::Snoozed { until, .. } => {
                let (until, now) = (local(*until), local(self.clock.now(cx)));
                let until = words::until_words(&until, &now);
                (format!("{} {until}.", strings::SNOOZED_UNTIL), "snoozed")
            }
        })
    }

    pub(super) fn open_task(&mut self, key: MessageKey, cx: &mut Context<Self>) {
        self.open = Some(key);
        cx.notify();
    }

    pub(super) fn read(key: MessageKey, cx: &mut Context<Self>) {
        cx.emit(Asked::Read(key));
    }

    pub(super) fn reply(key: MessageKey, cx: &mut Context<Self>) {
        cx.emit(Asked::Reply(key));
    }

    pub(super) fn show_waiting(kind: Kind, mails: &[MessageKey], cx: &mut Context<Self>) {
        cx.emit(Asked::Waiting(kind, Arc::from(mails)));
    }

    pub(super) fn copy(code: &str, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(code.to_owned()));
    }

    pub(super) fn show_all(&mut self, cx: &mut Context<Self>) {
        self.all = !self.all;
        cx.notify();
    }

    fn write_done(&mut self, key: MessageKey, done: bool) -> bool {
        let written = MailStore::open(&self.database).and_then(|mut s| s.set_done(key, done));
        if let Err(error) = &written {
            tracing::warn!(%error, "a mail was not ticked off");
        }
        self.not_saved = written.is_err();
        written.is_ok()
    }

    /// Keeps the line of `key` a moment longer, to fold it away.
    fn fold_away(&mut self, key: MessageKey, cx: &mut Context<Self>) {
        let listed = self.listed();
        let at = listed.iter().position(|task| task.key == key);
        let Some(at) = at.filter(|_| !cx.reduce_motion()) else {
            return;
        };
        let task = listed[at].clone();
        let open = self.open_line() == Some(key);
        self.folds += 1;
        let number = self.folds;
        self.folding = Some(Folding {
            task,
            at,
            open,
            number,
        });
        cx.spawn(async move |page, cx| {
            cx.background_executor().timer(NORMAL).await;
            // The window is closing if the page is gone.
            let _ = page.update(cx, |this, cx| {
                if this.folding.as_ref().is_some_and(|f| f.number == number) {
                    this.folding = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Ticks a mail off.
    pub(super) fn tick_off(&mut self, key: MessageKey, cx: &mut Context<Self>) {
        if !self.write_done(key, true) {
            cx.notify();
            return;
        }
        self.leave(key, Done::Ticked, cx);
    }

    /// Takes a mail off the page at once after it was written, opens the next line and
    /// offers to take that back.
    pub(super) fn leave(&mut self, key: MessageKey, done: Done, cx: &mut Context<Self>) {
        self.changes += 1;
        self.fold_away(key, cx);
        if self.open_line() == Some(key) {
            let listed = self.listed();
            let at = listed.iter().position(|task| task.key == key);
            let next = at.and_then(|at| {
                let below = listed.get(at + 1);
                below.or_else(|| listed.get(at.wrapping_sub(1)))
            });
            self.open = next.map(|task| task.key);
        }
        if let Load::Ready(today) = &mut self.load {
            today.tasks.retain(|task| task.key != key);
        }
        self.offer_back(key, done, cx);
        self.refresh(cx);
        cx.notify();
    }

    pub(super) fn offer_back(&mut self, key: MessageKey, done: Done, cx: &mut Context<Self>) {
        self.offered = Some((key, done));
        self.offers += 1;
        let offer = self.offers;
        cx.spawn(async move |page, cx| {
            cx.background_executor().timer(OFFERED).await;
            // The window is closing if the page is gone.
            let _ = page.update(cx, |this, cx| {
                if this.offers == offer {
                    this.offered = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Brings the mail back that was ticked off or put aside last.
    pub(crate) fn take_back(&mut self, cx: &mut Context<Self>) {
        let Some((key, done)) = self.offered.take() else {
            return;
        };
        // The line comes back, so it must not be there twice.
        self.folding = None;
        let written = match done {
            Done::Ticked => self.write_done(key, false),
            Done::Said {
                address, before, ..
            } => self.write_choice(key, &address, before).is_ok(),
            Done::Snoozed { before, .. } => {
                let written = self.write_snooze(key, before).is_ok();
                cx.emit(Asked::Aside);
                written
            }
        };
        if written {
            self.open = Some(key);
        }
        self.changes += 1;
        self.refresh(cx);
        cx.notify();
    }

    /// Opens the line `step` below the open one.
    fn step(&mut self, step: isize, cx: &mut Context<Self>) {
        let listed = self.listed();
        let Some(last) = listed.len().checked_sub(1) else {
            return;
        };
        let open = self.open_line();
        let at = listed.iter().position(|task| Some(task.key) == open);
        let row = at.unwrap_or(0).saturating_add_signed(step).min(last);
        self.open = Some(listed[row].key);
        self.scroll.scroll_to_item(row);
        cx.notify();
    }

    pub(super) fn on_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A button of the open line that has the keyboard keeps its keys.
        if !self.focus.is_focused(window) {
            return;
        }
        let held = event.keystroke.modifiers;
        let key = event.keystroke.key.as_str();
        if key == "z" && held.control {
            self.take_back(cx);
            return cx.stop_propagation();
        }
        if held.modified() {
            return;
        }
        let open = self.open_line();
        match (key, open) {
            ("up", _) => self.step(-1, cx),
            ("down", _) => self.step(1, cx),
            ("home", _) => self.step(isize::MIN, cx),
            ("end", _) => self.step(isize::MAX, cx),
            ("enter", Some(mail)) => Self::read(mail, cx),
            ("space", Some(mail)) => self.tick_off(mail, cx),
            _ => return,
        }
        cx.stop_propagation();
    }
}
