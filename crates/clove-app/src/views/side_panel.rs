//! The panel on the left: the start page and the addresses, later with their folders.

use clove_core::mail::Account;
use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, base::TestSupportExt as _, div, prelude::FluentBuilder as _, px,
};

use super::{Shell, ToggleSidebar};
use crate::{
    components::{IconButton, NavEntry, address_mark, icon, said},
    strings, theme,
};

/// Width with names, and folded to icons.
const WIDE: f32 = 196.;
const NARROW: f32 = 42.;

/// The side panel, `narrow` when folded to icons. `known` is false while the addresses
/// cannot be read; it then neither offers to add one nor says that there is none.
pub(super) fn side_panel(
    narrow: bool,
    accounts: &[Account],
    known: bool,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let text = theme::current(cx).colors.text;
    let start = NavEntry::new(
        "nav-start",
        icon("start", text),
        strings::START,
        // The start page is the only page so far, and it is on screen.
        |_, _, _| {},
    )
    .icon_only(narrow)
    .current(true);
    let entries = accounts.iter().map(|account| entry(account, narrow, cx));
    let entries: Vec<_> = entries.collect();
    let none = (!narrow && known && accounts.is_empty()).then(|| {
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
        .child(start)
        .child(heading(narrow, known, cx))
        .children(entries)
        .children(none)
        .into_any_element()
}

/// The entry of an address, which opens its settings until there is an inbox to filter.
fn entry(account: &Account, narrow: bool, cx: &mut Context<Shell>) -> NavEntry {
    let id = account.id;
    let settings = &account.settings;
    let mark = address_mark(settings.symbol, settings.color, cx);
    let open = cx.listener(move |this: &mut Shell, _, window, cx| {
        this.open_address(Some(id), window, cx);
    });
    let number = u64::try_from(id.0).unwrap_or_default();
    NavEntry::new(("address", number), mark, settings.name.clone(), open).icon_only(narrow)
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
