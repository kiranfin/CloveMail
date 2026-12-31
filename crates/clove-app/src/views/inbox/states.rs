//! What stands in place of the list, and above it: loading, empty and what went wrong.

use clove_core::mail::Account;
use clove_sync::SyncState;
use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, base::TestSupportExt as _, div, px,
};

use super::{Check, FolderPlace, Inbox, Load};
use crate::{
    accounts::EXPIRED,
    components::{ActionButton, ButtonKind, Late, failure_screen, said, state_screen},
    strings, theme,
    views::{AddAddress, start_page::broken_screen, sync_status::sync_status},
};

fn quiet(id: &'static str, heading: strings::Text, detail: strings::Text, cx: &App) -> AnyElement {
    let details = [detail.into()];
    state_screen(id, None, heading, details, Vec::new(), cx)
}

impl Inbox {
    /// The listed addresses with their state.
    fn shown(&self) -> impl Iterator<Item = (&Account, Option<SyncState>)> {
        let wanted = self.accounts.iter();
        let wanted = wanted.filter(|a| self.place.account().is_none_or(|only| only == a.id));
        wanted.map(|account| (account, self.states.get(&account.id).copied()))
    }

    /// What went wrong with the listed addresses, a line for each. `besides` is a state that
    /// is said elsewhere.
    fn failures(&self, besides: Option<SyncState>) -> Vec<SharedString> {
        let failed = self.shown().filter_map(|(account, state)| {
            let wrong = |s: &SyncState| {
                let said = matches!(
                    s,
                    SyncState::Failed(_) | SyncState::Refused(_) | SyncState::Full
                );
                said && Some(*s) != besides
            };
            let state = state.filter(wrong)?;
            let status = sync_status(Some(state));
            Some(format!("{}: {status}", account.settings.name).into())
        });
        failed.collect()
    }

    /// Whether mails of a listed address may still arrive.
    fn under_way(&self) -> bool {
        self.shown().any(|(_, state)| {
            !matches!(
                state,
                Some(SyncState::UpToDate { .. } | SyncState::Refused(_) | SyncState::Full)
            )
        })
    }

    /// What to show while there is no row, `None` if there are rows.
    pub(super) fn instead(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if let Some(broken) = self.broken {
            return Some(broken_screen("inbox-broken", broken, cx));
        }
        if self.accounts.is_empty() {
            return Some(no_address(cx));
        }
        match self.load {
            Load::Waiting => Some(loading(cx)),
            Load::Failed => Some(unreadable(cx)),
            Load::Ready(_) if !self.listed.is_empty() => None,
            Load::Ready(_) => Some(self.no_mails(cx)),
        }
    }

    fn no_mails(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.place.folder().is_some_and(FolderPlace::unwatched) {
            return self.no_mails_in_folder(cx);
        }
        let failures = self.failures(None);
        if !failures.is_empty() {
            let id = "inbox-unfetched";
            let none = Vec::new();
            return failure_screen(id, None, strings::FETCH_FAILED, failures, none, cx);
        }
        if self.under_way() {
            return loading(cx);
        }
        if self.place.folder().is_some() {
            return folder_empty(cx);
        }
        let (heading, detail) = (strings::INBOX_EMPTY, strings::INBOX_EMPTY_DETAIL);
        quiet("inbox-empty", heading, detail, cx)
    }

    /// An opened folder without mails: still looked at, not reached, or empty.
    fn no_mails_in_folder(&self, cx: &mut Context<Self>) -> AnyElement {
        match self.check {
            Some(Check::Running | Check::Landing) => loading(cx),
            Some(Check::Failed(error)) => {
                let again = cx.listener(|this: &mut Inbox, _, _, cx| {
                    this.check_opened(cx);
                    cx.notify();
                });
                let again =
                    ActionButton::new("folder-again", strings::TRY_AGAIN, ButtonKind::Secondary)
                        .on_click(again);
                let why = vec![sync_status(Some(SyncState::Failed(error))).into()];
                let id = "folder-failed";
                failure_screen(id, None, strings::FETCH_FAILED, why, vec![again], cx)
            }
            None => folder_empty(cx),
        }
    }

    /// A line above the mails while an address among them cannot be fetched.
    pub(super) fn trouble(&self, cx: &App) -> Option<AnyElement> {
        // The notice above the page says that a login expired.
        let mut failures = self.failures(Some(EXPIRED));
        if let Some(Check::Failed(error)) = self.check {
            let status = sync_status(Some(SyncState::Failed(error)));
            // Often the address as a whole fails, which is said above already.
            if !failures.iter().any(|line| line.ends_with(&status)) {
                failures.push(status.into());
            }
        }
        if self.not_saved {
            failures.push(strings::ACTION_FAILED.into());
        }
        if failures.is_empty() {
            return None;
        }
        let bad = theme::current(cx).colors.bad;
        let lines = div()
            .id("inbox-trouble")
            .test_support()
            .flex_shrink_0()
            .px(px(8.))
            .pb(px(6.))
            .text_size(px(12.))
            .text_color(bad)
            .children(failures.into_iter().map(said));
        Some(lines.into_any_element())
    }
}

fn folder_empty(cx: &App) -> AnyElement {
    let (id, heading) = ("folder-empty", strings::FOLDER_EMPTY);
    state_screen(id, None, heading, Vec::new(), Vec::new(), cx)
}

fn unreadable(cx: &mut Context<Inbox>) -> AnyElement {
    let again = cx.listener(|this: &mut Inbox, _, _, cx| {
        this.load = Load::Waiting;
        this.refresh(cx);
        cx.notify();
    });
    let again =
        ActionButton::new("inbox-again", strings::TRY_AGAIN, ButtonKind::Secondary).on_click(again);
    let none = Vec::new();
    let buttons = vec![again];
    state_screen(
        "inbox-failed",
        None,
        strings::INBOX_FAILED,
        none,
        buttons,
        cx,
    )
}

fn loading(cx: &App) -> AnyElement {
    let none = Vec::new();
    let buttons = Vec::new();
    let heading = strings::LOADING_MAILS;
    let screen = state_screen("inbox-loading", None, heading, none, buttons, cx);
    Late::new("inbox-late", screen).into_any_element()
}

pub(super) fn no_address(cx: &App) -> AnyElement {
    let add = ActionButton::new("inbox-add", strings::ADD_ADDRESS, ButtonKind::Primary)
        .on_click(|_, window, cx| window.dispatch_action(Box::new(AddAddress), cx));
    let details = [strings::NO_ADDRESS_DETAIL.into()];
    let buttons = vec![add];
    state_screen(
        "inbox-no-address",
        None,
        strings::NO_ADDRESS,
        details,
        buttons,
        cx,
    )
}
