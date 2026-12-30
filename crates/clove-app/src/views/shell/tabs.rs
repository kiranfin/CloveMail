//! The tabs of the open drafts in the title bar.

use clove_core::mail::AccountId;
use gpui_kit::{AnyElement, Context};

use super::{Shell, compose::Tab};
use crate::{
    components::{TabActions, TabItem, address_color, symbol_glyph, tab_strip},
    strings,
};

impl Shell {
    /// Whether a mail is written where the page would be.
    pub(in crate::views) fn composing(&self) -> bool {
        self.writing.composer().is_some()
    }

    /// How many drafts an address has, here and only on its server.
    pub(in crate::views) fn drafts_of_account(&self, account: AccountId) -> usize {
        let written = self.writing.drafts.iter().flatten();
        let written = written.filter(|saved| saved.draft.account == account);
        let elsewhere = self.writing.elsewhere.iter();
        written.count() + elsewhere.filter(|d| d.account == account).count()
    }

    /// The tabs of the title bar, if any mail is open.
    pub(super) fn tabs(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.writing.tabs.is_empty() {
            return None;
        }
        let items = self
            .writing
            .tabs
            .iter()
            .enumerate()
            .map(|(index, tab)| self.tab_item(index, tab, cx))
            .collect();
        let actions = Self::tab_actions(cx);
        Some(tab_strip(items, &self.writing.scroll, actions, cx))
    }

    fn tab_item(&self, index: usize, tab: &Tab, cx: &Context<Self>) -> TabItem {
        let composer = tab.composer.read(cx);
        let account = self
            .book
            .accounts()
            .iter()
            .find(|a| a.id == composer.account());
        let settings = account.map(|account| &account.settings);
        let subject = composer.title(cx);
        TabItem {
            label: if subject.trim().is_empty() {
                strings::NEW_MESSAGE.into()
            } else {
                subject
            },
            mark: settings.map(|s| (symbol_glyph(s.symbol), address_color(s.color, cx))),
            state: settings
                .map_or_else(String::new, |s| s.address.as_str().to_owned())
                .into(),
            current: self.writing.front == Some(index),
            unsaved: composer.unsaved(),
        }
    }

    fn tab_actions(cx: &mut Context<Self>) -> TabActions {
        let shell = cx.entity().downgrade();
        let (show, close, moved) = (shell.clone(), shell.clone(), shell);
        TabActions {
            show: Box::new(move |index, window, cx| {
                let _ = show.update(cx, |this, cx| this.show_tab(index, window, cx));
            }),
            close: Box::new(move |index, window, cx| {
                let _ = close.update(cx, |this, cx| this.close_tab(index, window, cx));
            }),
            // Tabs of drafts have nothing that would fill a menu.
            menu: Box::new(|_, _, _, _| {}),
            move_to: Box::new(move |from, to, _, cx| {
                let _ = moved.update(cx, |this, cx| this.move_tab(from, to, cx));
            }),
            close_label: strings::CLOSE_TAB.into(),
        }
    }

    fn move_tab(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        let tabs = &mut self.writing.tabs;
        if from >= tabs.len() || to >= tabs.len() {
            return;
        }
        let front = self.writing.front;
        let tab = tabs.remove(from);
        tabs.insert(to, tab);
        self.writing.front = front.map(|front| {
            if front == from {
                to
            } else {
                let without = front - usize::from(front > from);
                without + usize::from(without >= to)
            }
        });
        cx.notify();
    }
}
