//! The rules of an address in the window: opening their modal, its dialogs, and a rule made from a mail.

use clove_core::{
    mail::{AccountId, MessageKey},
    rules::{Compare, Condition, Matching, Part, RuleDefinition},
};
use clove_store::MailStore;
use gpui_kit::{AppContext as _, Context, Entity, Subscription, Window};

use super::{Page, Shell, ShowRules};
use crate::{
    strings,
    views::rules::{CopyDialog, CopyDone, EditorDone, RuleAsked, RuleEditor, RulesPage, Start},
};

/// The modal of rules and what is open above it.
#[derive(Default)]
pub(super) struct Rules {
    pub(super) page: Option<(Entity<RulesPage>, Subscription)>,
    pub(super) editor: Option<(Entity<RuleEditor>, Subscription)>,
    pub(super) copy: Option<(Entity<CopyDialog>, Subscription)>,
}

/// The conditions a mail gives: its mailing list, else its sender.
fn like(list: Option<String>, sender: &str) -> RuleDefinition {
    let condition = match list {
        Some(list) => Condition::List(list),
        None => Condition::Words {
            part: Part::Sender,
            compare: Compare::Is,
            value: sender.to_owned(),
        },
    };
    RuleDefinition {
        matching: Matching::All,
        conditions: vec![condition],
        deeds: Vec::new(),
        folder: None,
    }
}

impl Shell {
    /// The address the keys mean: the one shown, else the one of the picked mail, else the
    /// first.
    fn rules_address(&self, cx: &Context<Self>) -> Option<AccountId> {
        let inbox = self.inbox.read(cx);
        let shown = (self.page == Page::Inbox).then(|| inbox.only()).flatten();
        let picked = inbox.account_of(&inbox.picked_keys());
        let first = self.book.accounts().first().map(|account| account.id);
        shown.or(picked).or(first)
    }

    pub(super) fn show_rules_of_shown(
        &mut self,
        _: &ShowRules,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.asked() {
            return;
        }
        if let Some(account) = self.rules_address(cx) {
            self.show_rules(account, window, cx);
        }
    }

    /// Shows the rules of an address.
    pub(super) fn show_rules(
        &mut self,
        id: AccountId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let accounts = self.book.accounts();
        let Some(account) = accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let (database, others) = (self.database.clone(), accounts.len() > 1);
        let page = cx.new(|cx| RulesPage::new(database, account, others, cx));
        let asked =
            cx.subscribe_in(
                &page,
                window,
                |this, _, asked: &RuleAsked, window, cx| match asked {
                    RuleAsked::New => this.edit_shown_rule(Start::New, window, cx),
                    RuleAsked::Edit(rule) => {
                        this.edit_shown_rule(Start::Edit(rule.clone()), window, cx);
                    }
                    RuleAsked::Copy => this.copy_rules(window, cx),
                    RuleAsked::Close => {
                        this.close_rules();
                        this.give_back(window, cx);
                        cx.notify();
                    }
                },
            );
        page.update(cx, |page, cx| page.take_keys(window, cx));
        self.rules.page = Some((page, asked));
        cx.notify();
    }

    pub(super) fn close_rules(&mut self) {
        self.rules = Rules::default();
    }

    /// Opens the editor for the address whose rules are shown.
    fn edit_shown_rule(&mut self, start: Start, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((page, _)) = &self.rules.page {
            let account = page.read(cx).account();
            self.edit_rule(account, start, window, cx);
        }
    }

    fn edit_rule(
        &mut self,
        account: AccountId,
        start: Start,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (database, servers) = (self.database.clone(), self.book.servers());
        let editor = cx.new(|cx| RuleEditor::new(database, servers, account, start, window, cx));
        let done = cx.subscribe_in(&editor, window, |this, _, done: &EditorDone, window, cx| {
            this.rules.editor = None;
            this.give_back(window, cx);
            if done.changed {
                this.rules_changed(cx);
            }
            cx.notify();
        });
        self.rules.editor = Some((editor, done));
        cx.notify();
    }

    /// The list and the log are read anew, and so are the mails a rule may have moved.
    pub(super) fn rules_changed(&mut self, cx: &mut Context<Self>) {
        if let Some((page, _)) = &self.rules.page {
            page.update(cx, RulesPage::reload);
        }
        self.inform_inbox(cx);
    }

    fn copy_rules(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((page, _)) = &self.rules.page else {
            return;
        };
        let from = page.read(cx).account();
        let others = self.book.accounts().iter().filter(|a| a.id != from);
        let others = others.cloned().collect();
        let database = self.database.clone();
        let dialog = cx.new(|cx| CopyDialog::new(database, from, others, window, cx));
        let done = cx.subscribe_in(&dialog, window, |this, _, done: &CopyDone, window, cx| {
            this.rules.copy = None;
            this.give_back(window, cx);
            if done.copied {
                this.tell(strings::COPIED, cx);
            }
            cx.notify();
        });
        self.rules.copy = Some((dialog, done));
        cx.notify();
    }

    /// Opens a new rule that fits mails like this one, above the list it was picked in.
    pub(crate) fn rule_from_mail(
        &mut self,
        key: MessageKey,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let found = MailStore::open(&self.database).and_then(|store| store.message(key));
        let mail = match found {
            Ok(Some(mail)) => mail,
            Ok(None) => return,
            Err(error) => {
                tracing::warn!(%error, "no rule from a mail");
                self.tell(strings::ACTION_FAILED, cx);
                return;
            }
        };
        let start = like(mail.envelope.list, mail.envelope.from.address());
        self.edit_rule(mail.account, Start::FromMail(start), window, cx);
    }
}
