//! The calendar to choose the day a mail comes back on.

use clove_core::{
    mail::MessageKey,
    snooze::{month_days, on_day},
};
use gpui_kit::{
    App, Context, EventEmitter, FocusHandle, Focusable, InteractiveElement as _, IntoElement,
    KeyDownEvent, ParentElement as _, Render, Styled as _, Window, base::TestSupportExt as _, div,
};
use jiff::{ToSpan as _, ZonedDateTime, civil::Date};

use super::start_page::words::{month_title, whole_date};
use crate::{
    components::{ActionButton, ButtonKind, DayCell, DayGrid, Dialog, said},
    strings, theme,
};

/// The chosen day, `None` if the dialog was closed without one.
pub(crate) struct DayPicked(pub(crate) Option<Date>);

pub(crate) struct DayDialog {
    pub(crate) key: MessageKey,
    /// When it was opened.
    now: ZonedDateTime,
    chosen: Date,
    focus: FocusHandle,
    /// The days are one stop of the keyboard.
    days: FocusHandle,
}

impl EventEmitter<DayPicked> for DayDialog {}

/// The first day whose morning is still to come.
fn earliest(now: &ZonedDateTime) -> Date {
    let today = now.date();
    if on_day(today, now).is_some() {
        today
    } else {
        today.tomorrow().unwrap_or(today)
    }
}

impl DayDialog {
    pub(crate) fn new(
        key: MessageKey,
        now: ZonedDateTime,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let days = cx.focus_handle().tab_stop(true);
        days.focus(window, cx);
        Self {
            key,
            chosen: earliest(&now),
            now,
            focus: cx.focus_handle(),
            days,
        }
    }

    fn choose(&mut self, day: Date, cx: &mut Context<Self>) {
        self.chosen = day.max(earliest(&self.now));
        cx.notify();
    }

    fn turn(&mut self, months: i32, cx: &mut Context<Self>) {
        if let Ok(day) = self.chosen.checked_add(months.months()) {
            self.choose(day, cx);
        }
    }

    fn step(&mut self, days: i32, cx: &mut Context<Self>) {
        if let Ok(day) = self.chosen.checked_add(days.days()) {
            self.choose(day, cx);
        }
    }

    fn confirm(&mut self, cx: &mut Context<Self>) {
        cx.emit(DayPicked(Some(self.chosen)));
    }

    fn on_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "left" => self.step(-1, cx),
            "right" => self.step(1, cx),
            "up" => self.step(-7, cx),
            "down" => self.step(7, cx),
            "pageup" => self.turn(-1, cx),
            "pagedown" => self.turn(1, cx),
            "enter" => self.confirm(cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn grid(&self, cx: &mut Context<Self>) -> DayGrid {
        let shown = month_days(self.chosen);
        let first = earliest(&self.now);
        let cells = shown.iter().map(|&day| DayCell {
            number: day.day(),
            said: whole_date(day).into(),
            inside: day.month() == self.chosen.month(),
            open: day >= first,
            chosen: day == self.chosen,
        });
        let cells = cells.collect();
        let dialog = cx.entity().downgrade();
        let turned = dialog.clone();
        DayGrid::new(
            month_title(self.chosen),
            cells,
            move |place, _, cx: &mut App| {
                if let Some(&day) = shown.get(place) {
                    // The window is closing if the dialog is gone.
                    let _ = dialog.update(cx, |this, cx| this.choose(day, cx));
                }
            },
            move |months, _, cx: &mut App| {
                let _ = turned.update(cx, |this, cx| this.turn(months, cx));
            },
        )
    }
}

impl Render for DayDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = theme::current(cx).colors.muted;
        let grid = div()
            .id("day-grid")
            .test_support()
            .track_focus(&self.days)
            .on_key_down(cx.listener(|this: &mut Self, event, _, cx| this.on_key(event, cx)))
            .flex()
            .justify_center()
            .child(self.grid(cx));
        let remind = cx.listener(|this: &mut Self, _, _, cx| this.confirm(cx));
        let remind = ActionButton::new("day-confirm", strings::REMIND.get(), ButtonKind::Primary)
            .on_click(remind);
        let cancel = cx.listener(|_, _, _, cx| cx.emit(DayPicked(None)));
        let cancel = ActionButton::new("day-cancel", strings::CANCEL.get(), ButtonKind::Secondary)
            .on_click(cancel);
        let dialog = cx.entity().downgrade();
        Dialog::new(strings::PICK_DATE_TITLE.get(), &self.focus, move |_, cx| {
            // The window is closing if the dialog is gone.
            let _ = dialog.update(cx, |_, cx| cx.emit(DayPicked(None)));
        })
        .width(320.)
        .child(grid)
        .child(said(strings::PICK_DATE_NOTE.get()).text_color(muted))
        .buttons([remind, cancel])
    }
}

impl Focusable for DayDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
