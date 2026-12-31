//! Why the open mail is here, and what can be said about its sender.

use clove_core::{
    importance::{Choice, IMPORTANT, Reason},
    mail::MessageKey,
};
use clove_store::{MailStore, StoreError, Task};
use gpui_kit::{
    AnyElement, ClickEvent, Context, FocusHandle, IntoElement as _, Pixels, Point, Window,
};
use jiff::tz::TimeZone;

use super::{Load, StartPage, act::Done, words};
use crate::{
    components::{ActionButton, ButtonKind, TextButton, WhyCard},
    strings,
};

/// The card while it is open.
pub(super) struct Why {
    key: MessageKey,
    at: Point<Pixels>,
    focus: FocusHandle,
}

fn choice_button(task: &Task, choice: Choice, cx: &mut Context<StartPage>) -> ActionButton {
    let (id, label) = match choice {
        Choice::Always => ("why-always", strings::ALWAYS_IMPORTANT),
        Choice::Never => ("why-never", strings::NEVER_IMPORTANT),
    };
    // What holds already is taken back by a second click.
    let kind = if task.choice == Some(choice) {
        ButtonKind::Primary
    } else {
        ButtonKind::Secondary
    };
    let key = task.key;
    let say = cx.listener(move |this: &mut StartPage, _, window, cx| {
        this.say(key, choice, window, cx);
    });
    ActionButton::new(id, label.get(), kind).on_click(say)
}

impl StartPage {
    /// The link of the open line.
    pub(super) fn why_link(key: MessageKey, cx: &mut Context<Self>) -> AnyElement {
        let open = cx.listener(move |this: &mut Self, event: &ClickEvent, window, cx| {
            let focus = cx.focus_handle();
            focus.focus(window, cx);
            this.why = Some(Why {
                key,
                at: event.position(),
                focus,
            });
            cx.notify();
        });
        let (words, hint) = (strings::WHY_HERE.get(), strings::WHY_HINT.get());
        TextButton::new("task-why", words, hint, open).into_any_element()
    }

    fn close_why(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.why = None;
        self.take_keys(window, cx);
        cx.notify();
    }

    /// The card, while it is open and its mail is still listed.
    pub(super) fn why_card(&self, cx: &mut Context<Self>) -> Option<WhyCard> {
        let why = self.why.as_ref()?;
        let task = self.listed().iter().find(|task| task.key == why.key)?;
        let page = cx.entity().downgrade();
        let close = move |window: &mut Window, cx: &mut gpui_kit::App| {
            // The window is closing if the page is gone.
            let _ = page.update(cx, |this, cx| this.close_why(window, cx));
        };
        let mut card = WhyCard::new(strings::WHY_HERE.get(), why.at, &why.focus, close);
        if task.returned {
            card = card.line(strings::WHY_RETURNED.get(), None);
        }
        let sender = task.from.shown_as();
        for &reason in &task.reasons {
            let points = Some(reason.points()).filter(|&points| points != 0);
            card = card.line(words::sign_text(reason, sender), points);
        }
        let points: i32 = task.reasons.iter().copied().map(Reason::points).sum();
        let weighed = task.reasons.iter().all(|reason| reason.points() != 0);
        if weighed && (points >= IMPORTANT || !task.returned) {
            card = card.total(strings::WHY_TOTAL.get(), points);
        }
        if task.from.address().is_empty() {
            return Some(card);
        }
        let buttons = [Choice::Always, Choice::Never].map(|choice| choice_button(task, choice, cx));
        Some(card.buttons(buttons))
    }

    /// Writes what is said about an address and judges the mail of `key` at once; the
    /// others follow in the background. Returns what was said before.
    pub(super) fn write_choice(
        &mut self,
        key: MessageKey,
        address: &str,
        choice: Option<Choice>,
    ) -> Result<Option<Choice>, StoreError> {
        let written = MailStore::open(&self.database).and_then(|mut store| {
            let before = store.set_sender(address, choice)?;
            store.judge_importance(key, &TimeZone::system())?;
            Ok(before)
        });
        if let Err(error) = &written {
            tracing::warn!(%error, "what was said about a sender was not saved");
        }
        self.not_saved = written.is_err();
        written
    }

    fn say(
        &mut self,
        key: MessageKey,
        choice: Choice,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_why(window, cx);
        let Load::Ready(today) = &self.load else {
            return;
        };
        let Some(task) = today.tasks.iter().find(|task| task.key == key) else {
            return;
        };
        let now = (task.choice != Some(choice)).then_some(choice);
        let address = task.from.address().to_owned();
        let sender = task.from.shown_as().to_owned();
        let returned = task.returned;
        let Ok(before) = self.write_choice(key, &address, now) else {
            return;
        };
        let done = Done::Said {
            address,
            sender,
            before,
            now,
        };
        if now == Some(Choice::Never) && !returned {
            self.leave(key, done, cx);
            return;
        }
        self.changes += 1;
        self.offer_back(key, done, cx);
        self.refresh(cx);
    }
}
