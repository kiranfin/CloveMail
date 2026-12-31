//! The rows of the section: an address with its switch, and below it the interval.

use clove_core::mail::{Account, AccountId, EmptyEvery, EveryUnit};
use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    SharedString, Styled as _, Window, base::TestSupportExt as _, div, px,
};
use jiff::tz::TimeZone;

use super::{EmptyNow, Known, TrashSettings, now};
use crate::{
    components::{
        ActionButton, ButtonKind, Segmented, SettingRow, Switch, TextField, address_mark, said,
    },
    strings, theme,
    views::inbox::full_date,
};

/// What stands below the name of an address.
fn status(known: Known) -> SharedString {
    let Known { set, has_trash } = known;
    if !has_trash {
        return strings::NO_TRASH.into();
    }
    if set.stopped {
        return strings::EMPTYING_STOPPED.into();
    }
    if !set.enabled {
        return strings::EMPTYING_OFF.into();
    }
    let next = set.every.next(set.since);
    if next <= now() {
        return strings::NEXT_ROUND.into();
    }
    let date = full_date(next, &TimeZone::system());
    let day = date.split(',').next().unwrap_or_default();
    format!("{} {day}", strings::NEXT_TIME).into()
}

fn number_of(account: AccountId) -> u64 {
    u64::try_from(account.0).unwrap_or_default()
}

fn units(account: AccountId, every: EmptyEvery, cx: &mut Context<TrashSettings>) -> AnyElement {
    let options = [
        (EveryUnit::Days, strings::EVERY_DAYS.get()),
        (EveryUnit::Weeks, strings::EVERY_WEEKS.get()),
    ];
    let page = cx.entity().downgrade();
    let pick = move |unit, window: &mut Window, cx: &mut App| {
        // The window is closing if the page is gone.
        let _ = page.update(cx, |this, cx| this.pick_unit(account, unit, window, cx));
    };
    Segmented::new("trash-unit", &options, every.unit(), pick).into_any_element()
}

fn now_button(account: AccountId, cx: &mut Context<TrashSettings>) -> ActionButton {
    let ask = cx.listener(move |_, _, _, cx| cx.emit(EmptyNow(account)));
    let id = ("trash-now", number_of(account));
    ActionButton::new(id, strings::EMPTY_NOW, ButtonKind::SecondaryDanger)
        .small()
        .on_click(ask)
}

impl TrashSettings {
    /// The number, its unit and the button that empties now.
    fn interval(
        &mut self,
        account: AccountId,
        every: EmptyEvery,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (field, wrong) = self.number(account, every.count(), window, cx);
        let field = TextField::new("trash-number", strings::INTERVAL.get(), &field)
            .bare()
            .wrong(wrong);
        let row = div()
            .id(("trash-every", number_of(account)))
            .flex()
            .items_center()
            .gap(px(8.))
            .pb(px(10.))
            .child(said(strings::EVERY.get()))
            .child(div().w(px(64.)).child(field))
            .child(units(account, every, cx))
            .child(div().flex_1())
            .child(now_button(account, cx));
        let muted = theme::current(cx).colors.muted;
        let limits = wrong.then(|| {
            said(strings::INTERVAL_LIMITS.get())
                .id("trash-limits")
                .test_support()
                .pb(px(10.))
                .text_size(px(12.))
                .text_color(muted)
        });
        div()
            .flex()
            .flex_col()
            .child(row)
            .children(limits)
            .into_any_element()
    }

    fn address(
        &mut self,
        account: &Account,
        known: Known,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (settings, id) = (&account.settings, account.id);
        let row = SettingRow::new(("trash-row", number_of(id)), settings.name.clone())
            .sign(address_mark(settings.symbol, settings.color, cx))
            .note(status(known));
        if !known.has_trash {
            return row.into_any_element();
        }
        let toggle = cx.listener(move |this: &mut Self, _, _, cx| this.toggle(id, cx));
        let on = known.set.enabled;
        let switch = Switch::new(
            ("trash-auto", number_of(id)),
            strings::AUTO_EMPTY,
            on,
            toggle,
        );
        div()
            .flex()
            .flex_col()
            .child(row.control(switch))
            .child(self.interval(id, known.set.every, window, cx))
            .into_any_element()
    }
}

impl Render for TrashSettings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bad = theme::current(cx).colors.bad;
        let accounts = self.accounts.clone();
        let rows: Vec<_> = accounts
            .iter()
            .filter_map(|account| {
                let known = *self.known.as_ref()?.get(&account.id)?;
                Some(self.address(account, known, window, cx))
            })
            .collect();
        let trouble = (self.failed || self.known.is_none()).then(|| {
            let words = if self.failed {
                strings::ACTION_FAILED
            } else {
                strings::TRASH_UNREADABLE
            };
            said(words.get())
                .id("trash-trouble")
                .test_support()
                .text_color(bad)
        });
        div().flex().flex_col().children(rows).children(trouble)
    }
}
