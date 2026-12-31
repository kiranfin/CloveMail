//! The senders that are always or never important, to be taken back.

use clove_core::importance::Choice;
use clove_store::MailStore;
use gpui_kit::{AnyElement, Context, IntoElement as _};

use super::{SettingsPage, draw::quiet};
use crate::{
    components::{ActionButton, ButtonKind, SettingRow},
    strings,
};

impl SettingsPage {
    pub(super) fn read_senders(&mut self) {
        let read = MailStore::open(&self.database).and_then(|store| store.said_senders());
        self.senders = read
            .inspect_err(|error| tracing::warn!(%error, "the senders cannot be read"))
            .ok();
    }

    fn forget_sender(&mut self, address: &str, cx: &mut Context<Self>) {
        let written =
            MailStore::open(&self.database).and_then(|mut store| store.set_sender(address, None));
        if let Err(error) = &written {
            tracing::warn!(%error, "what was said about a sender was not taken back");
        }
        self.not_saved = written.is_err();
        self.read_senders();
        cx.notify();
    }

    pub(super) fn sender_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(senders) = &self.senders else {
            return vec![quiet("senders-unreadable", strings::SENDERS_UNREADABLE, cx)];
        };
        let failed = self
            .not_saved
            .then(|| quiet("sender-not-saved", strings::SENDER_NOT_SAVED, cx));
        if senders.is_empty() {
            let none = quiet("no-senders", strings::NO_SENDERS, cx);
            return failed.into_iter().chain([none]).collect();
        }
        let rows = senders
            .iter()
            .enumerate()
            .map(|(index, (address, choice))| {
                let said = match choice {
                    Choice::Always => strings::ALWAYS_IMPORTANT,
                    Choice::Never => strings::NEVER_IMPORTANT,
                };
                let of = address.clone();
                let forget = cx.listener(move |this: &mut Self, _, _, cx| {
                    this.forget_sender(&of, cx);
                });
                let button = ActionButton::new(
                    ("forget-sender", index),
                    strings::FORGET_SENDER,
                    ButtonKind::Secondary,
                )
                .small()
                .on_click(forget);
                SettingRow::new(("row-sender", index), address.clone())
                    .note(said.get())
                    .control(button)
                    .into_any_element()
            });
        failed.into_iter().chain(rows).collect()
    }
}
