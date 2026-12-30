//! The panel on the left: the start page, the bundled inbox and the addresses, later with
//! their folders.

use clove_core::mail::{Account, AccountId};
use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, base::TestSupportExt as _, div, prelude::FluentBuilder as _, px,
};

use super::{Shell, ToggleSidebar, shell::Page};
use crate::{
    components::{IconButton, NavEntry, address_mark, icon, said},
    strings, theme,
};

/// Width with names, and folded to icons.
const WIDE: f32 = 196.;
const NARROW: f32 = 42.;

/// What the panel shows.
pub(super) struct Shown<'a> {
    /// Folded to icons.
    pub(super) narrow: bool,
    pub(super) accounts: &'a [Account],
    /// False while the addresses cannot be read; the panel then neither offers to add one
    /// nor says that there is none.
    pub(super) known: bool,
    pub(super) page: Page,
    /// The address the inbox is narrowed to.
    pub(super) only: Option<AccountId>,
    /// How many mails of each address are unread, in the order of the accounts.
    pub(super) unread: Vec<usize>,
    /// The addresses whose login expired.
    pub(super) expired: Vec<AccountId>,
    /// How many drafts there are.
    pub(super) drafts: usize,
    /// How many mails have not gone out.
    pub(super) outgoing: usize,
    /// Whether a mail is written where the page would be.
    pub(super) composing: bool,
}

pub(super) fn side_panel(shown: &Shown<'_>, cx: &mut Context<Shell>) -> AnyElement {
    let (narrow, known) = (shown.narrow, shown.known);
    let pages = pages(shown, cx);
    let entries = shown.accounts.iter().zip(&shown.unread);
    let entries = entries.map(|(account, &unread)| {
        let current = shows(shown, Page::Inbox) && shown.only == Some(account.id);
        let expired = shown.expired.contains(&account.id);
        let mark = expired.then_some(strings::EXPIRED_MARK);
        let entry = entry(account, narrow, cx).count(unread).mark(mark);
        entry.current(current)
    });
    let entries: Vec<_> = entries.collect();
    let none = (!narrow && known && shown.accounts.is_empty()).then(|| {
        let muted = theme::current(cx).colors.muted;
        said(strings::NO_ADDRESS)
            .id("no-address")
            .test_support()
            .px(px(9.))
            .py(px(4.))
            .text_color(muted)
    });
    div()
        .id("sidebar")
        .test_support()
        .w(px(if narrow { NARROW } else { WIDE }))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .children(pages)
        .child(heading(narrow, known, cx))
        .children(entries)
        .children(none)
        .into_any_element()
}

/// Whether `page` is what is on screen.
fn shows(shown: &Shown<'_>, page: Page) -> bool {
    !shown.composing && shown.page == page
}

/// The entries above the addresses: the start page, the inbox of all of them, and the drafts
/// while there are any.
fn pages(shown: &Shown<'_>, cx: &mut Context<Shell>) -> Vec<NavEntry> {
    let text = theme::current(cx).colors.text;
    let start = NavEntry::new(
        "nav-start",
        icon("start", text),
        strings::START,
        cx.listener(|this: &mut Shell, _, _, cx| this.show_start(cx)),
    )
    .icon_only(shown.narrow)
    .current(shows(shown, Page::Start));
    let inbox = NavEntry::new(
        "nav-inbox",
        icon("inbox", text),
        strings::INBOX,
        cx.listener(|this: &mut Shell, _, _, cx| this.show_inbox(None, cx)),
    )
    .icon_only(shown.narrow)
    .count(shown.unread.iter().sum())
    .current(shows(shown, Page::Inbox) && shown.only.is_none());
    let mut pages = vec![start, inbox];
    // The page stays reachable while it is on screen, also when the last draft is gone.
    if shown.drafts > 0 || shown.page == Page::Drafts {
        let drafts = NavEntry::new(
            "nav-drafts",
            icon("compose", text),
            strings::DRAFTS,
            cx.listener(|this: &mut Shell, _, _, cx| this.show_drafts(cx)),
        )
        .icon_only(shown.narrow)
        .count(shown.drafts)
        .current(shows(shown, Page::Drafts));
        pages.push(drafts);
    }
    if shown.outgoing > 0 || shown.page == Page::Outbox {
        let outbox = NavEntry::new(
            "nav-outbox",
            icon("send", text),
            strings::OUTBOX,
            cx.listener(|this: &mut Shell, _, window, cx| this.show_outbox(window, cx)),
        )
        .icon_only(shown.narrow)
        .count(shown.outgoing)
        .current(shows(shown, Page::Outbox));
        pages.push(outbox);
    }
    pages
}

/// The entry of an address, which narrows the inbox to it. The right button opens its menu.
fn entry(account: &Account, narrow: bool, cx: &mut Context<Shell>) -> NavEntry {
    let id = account.id;
    let settings = &account.settings;
    let mark = address_mark(settings.symbol, settings.color, cx);
    let show = cx.listener(move |this: &mut Shell, _, _, cx| this.show_inbox(Some(id), cx));
    let shell = cx.entity().downgrade();
    let number = u64::try_from(id.0).unwrap_or_default();
    NavEntry::new(("address", number), mark, settings.name.clone(), show)
        .icon_only(narrow)
        .on_menu(move |position, window, cx| {
            // The window is closing if the shell is gone; then there is nothing to do.
            let _ = shell.update(cx, |this, cx| {
                this.open_address_menu(id, position, window, cx);
            });
        })
}

/// The word "addresses" with the buttons to add one and to fold the panel.
fn heading(narrow: bool, can_add: bool, cx: &App) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    let label = if narrow {
        strings::SIDEBAR_WIDE
    } else {
        strings::SIDEBAR_NARROW
    };
    let fold = IconButton::new("fold-sidebar", "panel", label, |_, window, cx| {
        window.dispatch_action(Box::new(ToggleSidebar), cx);
    });
    let add = (!narrow && can_add).then(|| {
        let label = strings::ADD_ADDRESS_HINT;
        IconButton::new("add-address", "plus", label, |_, window, cx| {
            window.dispatch_action(Box::new(super::AddAddress), cx);
        })
    });
    div()
        .h(px(30.))
        .mt(px(12.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(4.))
        .when(narrow, gpui_kit::Styled::justify_center)
        .when(!narrow, |this| {
            let title = said(strings::ADDRESSES)
                .flex_1()
                .pl(px(9.))
                .text_size(px(12.))
                .text_color(muted);
            this.child(title).children(add)
        })
        .child(fold)
        .into_any_element()
}
