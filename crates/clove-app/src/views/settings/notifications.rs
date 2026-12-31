//! The section of the messages of Windows: which mails, of which addresses and when not.

use clove_core::{
    mail::Account,
    notify::{Notifications, NotifyFor},
};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, ElementId, IntoElement as _, ParentElement as _, Pixels,
    Point, Styled as _, Window, div, px,
};

use super::{SettingsAsk, SettingsPage};
use crate::{
    components::{
        ActionButton, ButtonKind, CheckRow, MenuItem, MenuLine, OpenMenu, Segmented, SettingRow,
        Switch, address_mark,
    },
    strings,
};

/// Which end of the quiet time a menu of hours changes.
#[derive(Clone, Copy)]
enum End {
    From,
    To,
}

fn hour_name(hour: u8) -> String {
    format!("{hour:02}:00")
}

impl SettingsPage {
    /// Asks the window to save the choices with `change` made to them.
    fn notify_with(&self, change: impl FnOnce(&mut Notifications), cx: &mut Context<Self>) {
        let mut chosen = self.settings.notifications.clone();
        change(&mut chosen);
        cx.emit(SettingsAsk::Notify(chosen));
    }

    /// A switch that changes the choices with `change`.
    fn notify_switch(
        id: impl Into<ElementId>,
        label: impl Into<gpui_kit::SharedString>,
        on: bool,
        change: impl Fn(&mut Notifications) + 'static,
        cx: &mut Context<Self>,
    ) -> Switch {
        let toggle = cx.listener(move |this: &mut Self, _, _, cx| this.notify_with(&change, cx));
        Switch::new(id, label, on, toggle)
    }

    pub(super) fn notify_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let chosen = &self.settings.notifications;
        let mut rows = vec![self.for_row(cx)];
        let hide = Self::notify_switch(
            "notify-hide",
            strings::HIDE_CONTENT,
            chosen.hide_content,
            |chosen| chosen.hide_content ^= true,
            cx,
        );
        let hide = SettingRow::new("row-notify-hide", strings::HIDE_CONTENT)
            .note(strings::HIDE_CONTENT_NOTE)
            .control(hide);
        rows.push(hide.into_any_element());
        rows.extend(
            self.accounts
                .iter()
                .map(|account| self.muted_row(account, cx)),
        );
        rows.extend(self.quiet_rows(cx));
        rows
    }

    fn for_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let options = [
            (NotifyFor::All, strings::NOTIFY_ALL.get()),
            (NotifyFor::Important, strings::NOTIFY_IMPORTANT.get()),
            (NotifyFor::Nothing, strings::NOTIFY_NONE.get()),
        ];
        let page = cx.entity().downgrade();
        let pick = move |for_mails, _: &mut Window, cx: &mut App| {
            // The window is closing if the page is gone.
            let _ = page.update(cx, |this, cx| {
                this.notify_with(|chosen| chosen.for_mails = for_mails, cx);
            });
        };
        let chosen = self.settings.notifications.for_mails;
        SettingRow::new("row-notify-for", strings::NOTIFY_FOR)
            .note(strings::NOTIFY_FOR_NOTE)
            .control(Segmented::new("notify-for", &options, chosen, pick))
            .into_any_element()
    }

    fn muted_row(&self, account: &Account, cx: &mut Context<Self>) -> AnyElement {
        let settings = &account.settings;
        let number = account.id.0;
        let on = !self.settings.notifications.muted.contains(&number);
        let id = ("notify-address", u64::try_from(number).unwrap_or_default());
        let toggle = move |chosen: &mut Notifications| {
            if on {
                chosen.muted.push(number);
            } else {
                chosen.muted.retain(|&muted| muted != number);
            }
        };
        let label = settings.name.clone();
        let switch = Self::notify_switch(id, label, on, toggle, cx);
        SettingRow::new(("row-notify-address", id.1), settings.name.clone())
            .sign(address_mark(settings.symbol, settings.color, cx))
            .note(strings::NOTIFY_ADDRESS_NOTE)
            .control(switch)
            .into_any_element()
    }

    fn quiet_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let quiet = self.settings.notifications.quiet;
        let switch = Self::notify_switch(
            "notify-quiet",
            strings::QUIET_TIMES,
            quiet.on,
            |chosen| chosen.quiet.on ^= true,
            cx,
        );
        let head = SettingRow::new("row-quiet", strings::QUIET_TIMES)
            .note(strings::QUIET_NOTE)
            .control(switch);
        let mut rows = vec![head.into_any_element()];
        if quiet.on {
            let days =
                SettingRow::new("row-quiet-days", strings::QUIET_DAYS).control(self.day_boxes(cx));
            let from = SettingRow::new("row-quiet-from", strings::QUIET_FROM)
                .control(Self::hour_button("notify-from", End::From, quiet.from, cx));
            let to = SettingRow::new("row-quiet-to", strings::QUIET_TO)
                .note(strings::QUIET_TO_NOTE)
                .control(Self::hour_button("notify-to", End::To, quiet.to, cx));
            rows.extend([days, from, to].map(gpui_kit::IntoElement::into_any_element));
        }
        rows
    }

    fn day_boxes(&self, cx: &mut Context<Self>) -> AnyElement {
        let days = self.settings.notifications.quiet.days;
        let boxes =
            strings::SHORT_WEEKDAYS
                .iter()
                .zip(days)
                .enumerate()
                .map(|(day, (name, on))| {
                    let toggle = cx.listener(move |this: &mut Self, _, _, cx| {
                        this.notify_with(|chosen| chosen.quiet.days[day] ^= true, cx);
                    });
                    CheckRow::new(("notify-day", day), name.get(), on, toggle).inline()
                });
        div().flex().gap(px(2.)).children(boxes).into_any_element()
    }

    fn hour_button(id: &'static str, end: End, hour: u8, cx: &mut Context<Self>) -> ActionButton {
        let open = cx.listener(move |this: &mut Self, event: &ClickEvent, window, cx| {
            this.open_hours(end, event.position(), window, cx);
        });
        ActionButton::new(id, hour_name(hour), ButtonKind::Secondary)
            .small()
            .on_click(open)
    }

    fn open_hours(
        &mut self,
        end: End,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let quiet = self.settings.notifications.quiet;
        let now = match end {
            End::From => quiet.from,
            End::To => quiet.to,
        };
        let page = cx.entity().downgrade();
        let lines = (0..24_u8).map(|hour| {
            let page = page.clone();
            let pick = move |_: &mut Window, cx: &mut App| {
                // The window is closing if the page is gone.
                let _ = page.update(cx, |this, cx| {
                    let change = |chosen: &mut Notifications| match end {
                        End::From => chosen.quiet.from = hour,
                        End::To => chosen.quiet.to = hour,
                    };
                    this.notify_with(change, cx);
                });
            };
            MenuLine::Item(MenuItem::new(hour_name(hour), pick).checked(hour == now))
        });
        let close = |this: &mut Self, cx: &mut Context<Self>| {
            this.menu = None;
            cx.notify();
        };
        self.menu = Some(OpenMenu::new(lines.collect(), Some(at), close, window, cx));
        cx.notify();
    }
}
