//! The tab of the rules of a saved address: the page of the rules as a part of its dialog.

use gpui_kit::{Context, Entity};

use super::{AccountDialog, AccountEvent, folders::Tab};
use crate::views::rules::{RuleAsked, RulesPage};

impl AccountDialog {
    /// Takes the page of the rules and passes on what it asks for.
    pub(in crate::views) fn with_rules(
        mut self,
        page: Entity<RulesPage>,
        cx: &mut Context<Self>,
    ) -> Self {
        self.listening
            .push(cx.subscribe(&page, |_, _, asked: &RuleAsked, cx| {
                cx.emit(AccountEvent::Rules(asked.clone()));
            }));
        self.rules = Some(page);
        self
    }

    /// Opens the tab of the rules.
    pub(in crate::views) fn show_rules(&mut self, cx: &mut Context<Self>) {
        self.folders.tab = Tab::Rules;
        cx.notify();
    }

    /// The page of the rules, so that the window can have it read anew.
    pub(in crate::views) fn rules(&self) -> Option<Entity<RulesPage>> {
        self.rules.clone()
    }
}
