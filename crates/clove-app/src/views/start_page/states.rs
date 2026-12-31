//! What the start page shows instead of its lines, and what it says about the addresses.

use clove_core::mail::Account;
use clove_store::Today;
use clove_sync::SyncState;
use gpui_kit::{
    AnyElement, App, Context, IntoElement as _, ParentElement as _, SharedString, Styled as _, div,
    px,
};
use jiff::ZonedDateTime;

use super::{Load, StartPage, draw};
use crate::{
    accounts::{Broken, EXPIRED},
    components::{ActionButton, ButtonKind, Late, failure_screen, icon, state_screen},
    strings, theme,
    views::{AddAddress, RebuildDatabase, inbox::date_label, sync_status::sync_status},
};

fn sign(name: &'static str, cx: &App) -> AnyElement {
    let accent = theme::current(cx).colors.accent;
    icon(name, accent).size(px(40.)).into_any_element()
}

/// Says that the database cannot be used, and why.
pub(crate) fn broken_screen(id: &'static str, broken: Broken, cx: &App) -> AnyElement {
    let detail = match broken {
        Broken::Newer => strings::DATABASE_NEWER,
        Broken::Damaged => strings::DATABASE_DAMAGED,
        Broken::NotUpgraded => strings::DATABASE_NOT_UPGRADED,
        Broken::Unreadable => strings::DATABASE_UNREADABLE,
    };
    let details = [detail.into()];
    let rebuild = (broken == Broken::Damaged).then(|| {
        ActionButton::new("rebuild-database", strings::REBUILD, ButtonKind::Primary)
            .on_click(|_, window, cx| window.dispatch_action(Box::new(RebuildDatabase), cx))
    });
    let buttons = rebuild.into_iter().collect();
    let sign = Some(sign("warn", cx));
    failure_screen(id, sign, strings::NO_DATABASE, details, buttons, cx)
}

/// A whole page with a word in it, above the picture.
fn alone(screen: AnyElement, cx: &App) -> AnyElement {
    let above = div().flex().flex_col().child(screen);
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(draw::with_picture(above, cx))
        .into_any_element()
}

fn quiet(id: &'static str, heading: strings::Text, cx: &App) -> AnyElement {
    let (details, buttons) = (Vec::new(), Vec::new());
    state_screen(id, None, heading, details, buttons, cx)
}

impl StartPage {
    /// The page while there is nothing to list: no database, no address or no reading yet.
    pub(super) fn instead(&self, cx: &mut Context<Self>) -> AnyElement {
        if let Some(broken) = self.broken {
            return alone(broken_screen("start-broken", broken, cx), cx);
        }
        if self.accounts.is_empty() {
            return alone(no_address(cx), cx);
        }
        if matches!(self.load, Load::Failed) {
            let again = cx.listener(|this: &mut Self, _, _, cx| {
                this.load = Load::Waiting;
                this.refresh(cx);
                cx.notify();
            });
            let again = ActionButton::new("start-again", strings::TRY_AGAIN, ButtonKind::Secondary)
                .on_click(again);
            let (id, heading) = ("start-failed", strings::START_FAILED);
            let screen = state_screen(id, None, heading, Vec::new(), vec![again], cx);
            return alone(screen, cx);
        }
        let looking = quiet("start-loading", strings::LOOKING, cx);
        alone(Late::new("start-late", looking).into_any_element(), cx)
    }

    /// What stands in the middle while nothing is important: the first fetch, a fetch that
    /// never worked, or the good news.
    pub(super) fn empty(&self, today: &Today, cx: &App) -> AnyElement {
        let never = today.synced.is_empty();
        let under_way = self.accounts.iter().any(|account| {
            let state = self.states.get(&account.id);
            !today.synced.contains_key(&account.id) && !matches!(state, Some(SyncState::Failed(_)))
        });
        if never && under_way {
            return quiet("start-first", strings::FIRST_FETCH, cx);
        }
        if never {
            return quiet("start-unfetched", strings::FETCH_FAILED, cx);
        }
        let detail = if today.waiting.is_empty() {
            strings::NOTHING_NEW
        } else {
            strings::NEW_AT_THE_RIGHT
        };
        let details = [detail.into()];
        let none = Vec::new();
        let sign = Some(sign("check", cx));
        state_screen(
            "start-nothing",
            sign,
            strings::NOTHING_WAITS,
            details,
            none,
            cx,
        )
    }

    /// A line for each address that is fetched for the first time, or cannot be reached;
    /// then with the age of what is shown. A login that expired is said above the page.
    pub(super) fn status_lines(&self, today: &Today, now: &ZonedDateTime) -> Vec<SharedString> {
        let line = |account: &Account| {
            let state = self.states.get(&account.id).copied();
            let synced = today.synced.get(&account.id);
            let wrong = matches!(
                state,
                Some(SyncState::Failed(_) | SyncState::Refused(_) | SyncState::Full)
            );
            let first = synced.is_none() && !matches!(state, Some(SyncState::UpToDate { .. }));
            if state == Some(EXPIRED) || !(wrong || first) {
                return None;
            }
            let status = sync_status(state);
            let name = &account.settings.name;
            let age = synced.filter(|_| wrong).map(|&second| {
                let time = date_label(second, now);
                format!(" {} {time}.", strings::AS_OF)
            });
            Some(format!("{name}: {status}{}", age.unwrap_or_default()).into())
        };
        self.accounts.iter().filter_map(line).collect()
    }
}

fn no_address(cx: &App) -> AnyElement {
    let add = ActionButton::new("start-add", strings::ADD_ADDRESS, ButtonKind::Primary)
        .on_click(|_, window, cx| window.dispatch_action(Box::new(AddAddress), cx));
    let details = [strings::NO_ADDRESS_DETAIL.into()];
    let sign = Some(sign("inbox", cx));
    state_screen(
        "start-empty",
        sign,
        strings::NO_ADDRESS,
        details,
        vec![add],
        cx,
    )
}
