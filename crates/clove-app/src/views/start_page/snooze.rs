//! Putting a mail of the start page aside: the buttons of the open line and their menu.

use clove_core::{
    mail::MessageKey,
    snooze::{Choice, on_day},
};
use clove_store::{MailStore, Snooze, StoreError};
use gpui_kit::{
    AnyElement, ClickEvent, Context, IntoElement as _, Pixels, Point, WeakEntity, Window,
};
use jiff::{ZonedDateTime, civil::Date};

use super::{Asked, StartPage, act::Done, draw::local, words};
use crate::{
    components::{ActionButton, ButtonKind, IconButton, MenuItem, MenuLine, OpenMenu},
    strings,
};

/// A handler of a menu entry that calls `act` on the page, if it still exists.
fn on_page(
    page: &WeakEntity<StartPage>,
    act: impl Fn(&mut StartPage, &mut Context<StartPage>) + 'static,
) -> impl Fn(&mut Window, &mut gpui_kit::App) + 'static {
    let page = page.clone();
    move |_, cx| {
        // The window is closing if the page is gone.
        let _ = page.update(cx, &act);
    }
}

fn choice_name(choice: Choice) -> strings::Text {
    match choice {
        Choice::Tonight => strings::TONIGHT,
        Choice::Tomorrow => strings::TOMORROW,
        Choice::NextWeek => strings::NEXT_WEEK,
    }
}

impl StartPage {
    /// "Remind me tomorrow", and the arrow to the other times.
    pub(super) fn later_buttons(&self, key: MessageKey, cx: &mut Context<Self>) -> [AnyElement; 2] {
        let tomorrow = cx.listener(move |this: &mut Self, _, window, cx| {
            this.take_keys(window, cx);
            this.snooze_by(key, Choice::Tomorrow, cx);
        });
        let label = strings::REMIND_TOMORROW.get();
        let tomorrow =
            ActionButton::new("task-later", label, ButtonKind::Secondary).on_click(tomorrow);
        let others = cx.listener(move |this: &mut Self, event: &ClickEvent, window, cx| {
            this.open_times(key, event.position(), window, cx);
        });
        let others = IconButton::new("task-later-more", "down", strings::OTHER_TIME, others)
            .silent(self.menu.is_some());
        [tomorrow.into_any_element(), others.into_any_element()]
    }

    fn now_here(&self, cx: &Context<Self>) -> ZonedDateTime {
        local(self.clock.now(cx))
    }

    fn time_lines(&self, key: MessageKey, cx: &Context<Self>) -> Vec<MenuLine> {
        let now = self.now_here(cx);
        let page = cx.entity().downgrade();
        let mut lines: Vec<_> = Choice::ALL
            .into_iter()
            .filter_map(|choice| {
                let until = words::until_words(&choice.at(&now)?, &now);
                let pick = on_page(&page, move |this, cx| this.snooze_by(key, choice, cx));
                let item = MenuItem::new(choice_name(choice).get(), pick);
                Some(MenuLine::Item(item.shortcut(Some(until.into()))))
            })
            .collect();
        let date = on_page(&page, move |_, cx| cx.emit(Asked::Day(key)));
        let date = MenuLine::Item(MenuItem::new(strings::PICK_DATE.get(), date));
        lines.extend([MenuLine::Separator, date]);
        lines
    }

    fn open_times(
        &mut self,
        key: MessageKey,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let lines = self.time_lines(key, cx);
        let close = |this: &mut Self, cx: &mut Context<Self>| {
            this.menu = None;
            cx.notify();
        };
        self.menu = Some(OpenMenu::new(lines, Some(at), close, window, cx));
        cx.notify();
    }

    fn snooze_by(&mut self, key: MessageKey, choice: Choice, cx: &mut Context<Self>) {
        if let Some(until) = choice.at(&self.now_here(cx)) {
            self.snooze(key, until.timestamp().as_second(), cx);
        }
    }

    /// Puts a mail aside until the morning of `day`.
    pub(crate) fn snooze_to(&mut self, key: MessageKey, day: Date, cx: &mut Context<Self>) {
        if let Some(until) = on_day(day, &self.now_here(cx)) {
            self.snooze(key, until.timestamp().as_second(), cx);
        }
    }

    /// Writes how long a mail waits. Returns what it was before, `None` if that failed.
    pub(super) fn write_snooze(
        &mut self,
        key: MessageKey,
        to: Option<Snooze>,
    ) -> Result<Option<Snooze>, StoreError> {
        let written = MailStore::open(&self.database).and_then(|mut s| s.set_snooze(key, to));
        if let Err(error) = &written {
            tracing::warn!(%error, "a mail was not put aside");
        }
        self.not_saved = written.is_err();
        written
    }

    fn snooze(&mut self, key: MessageKey, until: i64, cx: &mut Context<Self>) {
        let at = self.clock.now(cx);
        let Ok(before) = self.write_snooze(key, Some(Snooze { until, at })) else {
            cx.notify();
            return;
        };
        cx.emit(Asked::Aside);
        self.leave(key, Done::Snoozed { before, until }, cx);
    }
}
