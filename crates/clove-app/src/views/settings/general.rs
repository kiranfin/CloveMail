//! The sections whose rows come from the settings and the addresses: addresses, reading,
//! writing, rules and spam, language and motion.

use clove_core::{Glance, LanguageChoice, UndoWindow, mail::Account};
use gpui_kit::{
    AnyElement, App, Context, IntoElement as _, ParentElement as _, Styled as _, div, px,
};

use super::{SettingsAsk, SettingsPage};
use crate::{
    components::{ActionButton, ButtonKind, Segmented, SettingRow, Switch, address_mark},
    strings,
    views::start_page::broken_screen,
};

/// The row of an address, with its mark and a button.
fn address_row(
    account: &Account,
    id: &'static str,
    label: strings::Text,
    ask: fn(clove_core::mail::AccountId) -> SettingsAsk,
    cx: &mut Context<SettingsPage>,
) -> SettingRow {
    let settings = &account.settings;
    let account = account.id;
    let number = u64::try_from(account.0).unwrap_or_default();
    let act = cx.listener(move |_, _, _, cx| cx.emit(ask(account)));
    let button = ActionButton::new((id, number), label, ButtonKind::Secondary)
        .small()
        .on_click(act);
    SettingRow::new(("address-row", number), settings.name.clone())
        .sign(address_mark(settings.symbol, settings.color, cx))
        .control(button)
}

impl SettingsPage {
    pub(super) fn address_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if let Some(broken) = self.broken {
            let screen = broken_screen("settings-broken", broken, cx);
            return vec![
                div()
                    .h(px(240.))
                    .flex()
                    .flex_col()
                    .child(screen)
                    .into_any_element(),
            ];
        }
        let rows = self.accounts.iter().map(|account| {
            let edit = strings::EDIT;
            address_row(account, "settings-edit", edit, SettingsAsk::EditAddress, cx)
                .note(account.settings.address.as_str().to_owned())
                .into_any_element()
        });
        let mut rows: Vec<_> = rows.collect();
        let add = cx.listener(|_, _, _, cx| cx.emit(SettingsAsk::AddAddress));
        let add = ActionButton::new("settings-add", strings::ADD_ADDRESS, ButtonKind::Secondary)
            .on_click(add);
        rows.push(div().flex().pt(px(12.)).child(add).into_any_element());
        rows
    }

    pub(super) fn glance_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let toggle = cx.listener(|_, _, _, cx| cx.emit(SettingsAsk::Glance));
        let shown = self.settings.glance == Glance::Shown;
        let switch = Switch::new("settings-glance", strings::GLANCE, shown, toggle);
        SettingRow::new("row-glance", strings::GLANCE)
            .note(strings::GLANCE_NOTE)
            .control(switch)
            .into_any_element()
    }

    pub(super) fn pictures_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let toggle = cx.listener(|_, _, _, cx| cx.emit(SettingsAsk::Pictures));
        let on = self.settings.load_pictures;
        let switch = Switch::new("settings-pictures", strings::AUTO_PICTURES, on, toggle);
        SettingRow::new("row-pictures", strings::AUTO_PICTURES)
            .note(strings::AUTO_PICTURES_NOTE)
            .control(switch)
            .into_any_element()
    }

    pub(super) fn undo_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let options = UndoWindow::ALL.map(|undo| {
            let label = match undo {
                UndoWindow::Off => strings::UNDO_OFF,
                UndoWindow::Five => strings::UNDO_FIVE,
                UndoWindow::Ten => strings::UNDO_TEN,
                UndoWindow::Thirty => strings::UNDO_THIRTY,
            };
            (undo, label.get())
        });
        let page = cx.entity().downgrade();
        let pick = move |undo, _: &mut gpui_kit::Window, cx: &mut App| {
            // The window is closing if the page is gone.
            let _ = page.update(cx, |_, cx| cx.emit(SettingsAsk::Undo(undo)));
        };
        let control = Segmented::new("settings-undo", &options, self.settings.undo, pick);
        SettingRow::new("row-undo", strings::UNDO_MENU)
            .note(strings::UNDO_NOTE)
            .control(control)
            .into_any_element()
    }

    /// The rules of each address, and below them the spam filter.
    pub(super) fn rule_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let rows = self.accounts.iter().map(|account| {
            let open = strings::OPEN_RULES;
            address_row(account, "settings-rules", open, SettingsAsk::Rules, cx).into_any_element()
        });
        let mut rows: Vec<_> = rows.collect();
        rows.push(self.spam.clone().into_any_element());
        rows
    }

    pub(super) fn language_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let options = [
            (LanguageChoice::System, strings::LANGUAGE_SYSTEM.get()),
            (LanguageChoice::German, strings::LANGUAGE_GERMAN),
            (LanguageChoice::English, strings::LANGUAGE_ENGLISH),
        ];
        let page = cx.entity().downgrade();
        let pick = move |language, _: &mut gpui_kit::Window, cx: &mut App| {
            // The window is closing if the page is gone.
            let _ = page.update(cx, |_, cx| cx.emit(SettingsAsk::Language(language)));
        };
        let language = self.settings.language;
        let language = Segmented::new("settings-language", &options, language, pick);
        let toggle = cx.listener(|_, _, _, cx| cx.emit(SettingsAsk::Motion));
        let reduced = cx.reduce_motion();
        let motion = Switch::new("settings-motion", strings::REDUCE_MOTION, reduced, toggle);
        vec![
            SettingRow::new("row-language", strings::LANGUAGE)
                .control(language)
                .into_any_element(),
            SettingRow::new("row-motion", strings::REDUCE_MOTION)
                .note(strings::MOTION_NOTE)
                .control(motion)
                .into_any_element(),
        ]
    }
}
