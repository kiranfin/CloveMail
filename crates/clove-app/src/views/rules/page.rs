//! The rules of one address, as a tab of its dialog: the list in the order they run, and what
//! they did.

use std::path::PathBuf;

use super::lines::entry;
use crate::{
    components::{ActionButton, ButtonKind, Late, failure_screen, said, state_screen},
    strings, theme,
};
use clove_core::{
    mail::{Account, AccountId},
    rules::Rule,
};
use clove_store::{Folder, Logged, MailStore};
use gpui_kit::{
    AnyElement, AppContext as _, Context, EventEmitter, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, SharedString, Styled as _, Window,
    base::TestSupportExt as _, div, px,
};

/// How many entries of the log are listed.
const LOGGED: usize = 100;

/// What the page asks of the window.
#[derive(Clone)]
pub(crate) enum RuleAsked {
    New,
    Edit(Rule),
    Copy,
}

impl EventEmitter<RuleAsked> for RulesPage {}

pub(super) struct Read {
    pub(super) rules: Vec<Rule>,
    pub(super) folders: Vec<Folder>,
    pub(super) history: Vec<(Logged, Option<String>)>,
}

enum State {
    Loading,
    Failed,
    Ready(Read),
}

pub(crate) struct RulesPage {
    database: PathBuf,
    pub(super) account: Account,
    /// Whether there is another address to copy to.
    others: bool,
    state: State,
    /// Counts the reads, so that a late one is dropped.
    turn: u64,
    trouble: Option<strings::Text>,
}

fn read(database: &std::path::Path, account: AccountId) -> clove_store::Result<Read> {
    let store = MailStore::open(database)?;
    Ok(Read {
        rules: store.rules(account)?,
        folders: store.folders(account)?,
        history: store.rule_history(account)?,
    })
}

impl RulesPage {
    pub(crate) fn new(
        database: PathBuf,
        account: Account,
        others: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut page = Self {
            database,
            account,
            others,
            state: State::Loading,
            turn: 0,
            trouble: None,
        };
        page.reload(cx);
        page
    }

    /// Reads the rules and the log anew.
    pub(crate) fn reload(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        let (turn, database, account) = (self.turn, self.database.clone(), self.account.id);
        cx.spawn(async move |page, cx| {
            let found = cx
                .background_spawn(async move { read(&database, account) })
                .await;
            // The window is closing if the page is gone.
            let _ = page.update(cx, |this, cx| {
                if this.turn != turn {
                    return;
                }
                this.state = match found {
                    Ok(found) => State::Ready(found),
                    Err(error) => {
                        tracing::warn!(%error, "the rules cannot be read");
                        State::Failed
                    }
                };
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn change(
        &mut self,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut MailStore) -> clove_store::Result<()>,
    ) {
        let done = MailStore::open(&self.database).and_then(|mut store| change(&mut store));
        self.trouble = done.err().map(|error| {
            tracing::warn!(%error, "a rule was not saved");
            strings::RULE_NOT_SAVED
        });
        self.reload(cx);
    }

    fn heading(&self, cx: &mut Context<Self>) -> AnyElement {
        let new = ActionButton::new("new-rule", strings::NEW_RULE, ButtonKind::Primary)
            .icon("plus")
            .on_click(cx.listener(|_, _, _, cx| cx.emit(RuleAsked::New)));
        let empty = matches!(&self.state, State::Ready(read) if read.rules.is_empty());
        let copy = (self.others && !empty).then(|| {
            ActionButton::new("copy-rules", strings::COPY_RULES, ButtonKind::Secondary)
                .on_click(cx.listener(|_, _, _, cx| cx.emit(RuleAsked::Copy)))
        });
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(8.))
            .justify_end()
            .children(copy)
            .child(new)
            .into_any_element()
    }

    fn list(&self, read: &Read, cx: &mut Context<Self>) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        let lines: Vec<_> = read
            .rules
            .iter()
            .enumerate()
            .map(|(at, rule)| self.line(at, rule, read, cx))
            .collect();
        let history: Vec<_> = read
            .history
            .iter()
            .take(LOGGED)
            .enumerate()
            .map(|(at, one)| entry(at, one, read, cx))
            .collect();
        let empty = read.rules.is_empty().then(|| {
            div()
                .id("no-rules")
                .test_support()
                .py(px(16.))
                .child(said(strings::NO_RULES.get()).font_weight(FontWeight::SEMIBOLD))
                .child(said(strings::NO_RULES_DETAIL.get()).text_color(muted))
        });
        let never = history
            .is_empty()
            .then(|| said(strings::NEVER_RUN.get()).text_color(muted));
        let column = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(8.))
            .child(said(strings::RULES_NOTE.get()).text_color(muted))
            .children(empty)
            .children(lines)
            .child(
                said(strings::LAST_RUN.get())
                    .pt(px(12.))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .children(never)
            .child(div().flex().flex_col().children(history));
        column.into_any_element()
    }
}

impl Render for RulesPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let none = Vec::<SharedString>::new();
        let content = match &self.state {
            State::Loading => {
                let heading = strings::RULES_LOADING;
                let screen = state_screen("rules-loading", None, heading, none, Vec::new(), cx);
                Late::new("rules-late", screen).into_any_element()
            }
            State::Failed => {
                let again =
                    ActionButton::new("rules-again", strings::TRY_AGAIN, ButtonKind::Secondary)
                        .on_click(cx.listener(|this: &mut Self, _, _, cx| this.reload(cx)));
                failure_screen(
                    "rules-failed",
                    None,
                    strings::RULES_FAILED,
                    none,
                    vec![again],
                    cx,
                )
            }
            State::Ready(read) => self.list(read, cx),
        };
        let trouble = self.trouble.map(|text| {
            let bad = theme::current(cx).colors.bad;
            said(text.get()).text_color(bad)
        });
        // The screens for loading and failure fill their place, which here has no height.
        let content = match self.state {
            State::Ready(_) => content,
            _ => div()
                .flex()
                .flex_col()
                .h(px(200.))
                .child(content)
                .into_any_element(),
        };
        div()
            .id("rules-page")
            .test_support()
            .flex_shrink_0()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(self.heading(cx))
            .children(trouble)
            .child(content)
    }
}
