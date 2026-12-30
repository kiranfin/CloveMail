//! What is done from the start page, by click and by key.

use std::{sync::Arc, time::Duration};

use clove_core::{kinds::Kind, mail::MessageKey};
use clove_store::MailStore;
use gpui_kit::{ClipboardItem, Context, KeyDownEvent, Window};

use super::{Asked, Load, StartPage};

/// How long the word about a ticked off mail stands.
const OFFERED: Duration = Duration::from_secs(8);

impl StartPage {
    /// Puts the keyboard on the list.
    pub(crate) fn take_keys(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
    }

    /// The mail ticked off last, while that can be taken back.
    pub(crate) fn ticked(&self) -> Option<MessageKey> {
        self.ticked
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

    /// Ticks a mail off. It leaves the page at once, and the next line opens.
    pub(super) fn tick_off(&mut self, key: MessageKey, cx: &mut Context<Self>) {
        if !self.write_done(key, true) {
            cx.notify();
            return;
        }
        self.changes += 1;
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
        self.offer_back(key, cx);
        self.refresh(cx);
        cx.notify();
    }

    fn offer_back(&mut self, key: MessageKey, cx: &mut Context<Self>) {
        self.ticked = Some(key);
        self.offers += 1;
        let offer = self.offers;
        cx.spawn(async move |page, cx| {
            cx.background_executor().timer(OFFERED).await;
            // The window is closing if the page is gone.
            let _ = page.update(cx, |this, cx| {
                if this.offers == offer {
                    this.ticked = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Brings the mail ticked off last back.
    pub(crate) fn take_back(&mut self, cx: &mut Context<Self>) {
        let Some(key) = self.ticked.take() else {
            return;
        };
        if self.write_done(key, false) {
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
