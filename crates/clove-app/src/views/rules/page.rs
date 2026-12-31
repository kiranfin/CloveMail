//! The page of the rules of one address: the list in the order they run, and what they did.

use std::path::PathBuf;

use super::lines::entry;
use crate::{
    components::{
        ActionButton, ButtonKind, Late, Modal, Scrolled, failure_screen, said, state_screen,
    },
    strings, theme,
};
use clove_core::{
    mail::{Account, AccountId},
    rules::Rule,
};
use clove_store::{Folder, Logged, MailStore};
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, EventEmitter, FocusHandle, Focusable, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, SharedString, Styled as _,
    Window, base::TestSupportExt as _, div, px,
};

/// How many entries of the log are listed.
const LOGGED: usize = 100;

/// What the page asks of the window.
pub(crate) enum RuleAsked {
    New,
    Edit(Rule),
    Copy,
    Close,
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
    focus: FocusHandle,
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
            focus: cx.focus_handle(),
            trouble: None,
        };
        page.reload(cx);
        page
    }

    /// Puts the keyboard at the start of the modal.
    pub(crate) fn take_keys(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
    }

    pub(crate) fn account(&self) -> AccountId {
        self.account.id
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
        let muted = theme::current(cx).colors.muted;
        let name = format!("{}, {}", self.account.settings.name, strings::RULES_ORDER);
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
            .px(px(18.))
            .child(said(name).flex_1().min_w_0().truncate().text_color(muted))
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
            .gap(px(8.))
            .px(px(18.))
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
        Scrolled::column("rules-scroll", column)
            .flex_1()
            .min_h_0()
            .into_any_element()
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
            said(text.get()).px(px(18.)).text_color(bad)
        });
        let heading = self.heading(cx);
        let page = div()
            .id("rules-page")
            .test_support()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(8.))
            .py(px(12.))
            .child(heading)
            .children(trouble)
            .child(content);
        let asks = cx.entity().downgrade();
        let close = move |_: &mut Window, cx: &mut App| {
            // The window is closing if the page is gone.
            let _ = asks.update(cx, |_, cx| cx.emit(RuleAsked::Close));
        };
        let modal = Modal::new(strings::RULES, &self.focus, close).child(page);
        div().absolute().inset_0().child(modal)
    }
}

impl Focusable for RulesPage {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
