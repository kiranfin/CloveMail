//! The panel on the left: the start page, the bundled inbox and the addresses with their
//! folders.

use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, Window, base::TestSupportExt as _, base::motion::transition, div,
    prelude::FluentBuilder as _, px,
};

use super::{Shell, ToggleSidebar, shell::Page};
use crate::{
    components::{IconButton, NORMAL, NavEntry, curve, icon, said},
    strings, theme,
};

/// Width with names, and folded to icons.
const WIDE: f32 = 216.;
const NARROW: f32 = 42.;

/// What the panel shows.
pub(super) struct Shown {
    /// Folded to icons.
    pub(super) narrow: bool,
    /// Whether there is no address.
    pub(super) none: bool,
    /// False while the addresses cannot be read; the panel then neither offers to add one
    /// nor says that there is none.
    pub(super) known: bool,
    pub(super) page: Page,
    /// The page whose entry here is what is on screen. `None` while a mail is written, or
    /// while the page is narrowed to something of the list below.
    pub(super) current: Option<Page>,
    /// How many mails of all inboxes are unread.
    pub(super) unread: usize,
    /// How many mails wait for later.
    pub(super) later: usize,
    /// How many drafts there are.
    pub(super) drafts: usize,
    /// How many mails have not gone out.
    pub(super) outgoing: usize,
    /// The folders put at the top, `None` while there are none.
    pub(super) favorites: Option<AnyElement>,
    /// The addresses with their folders.
    pub(super) list: AnyElement,
}

pub(super) fn side_panel(shown: Shown, window: &mut Window, cx: &mut Context<Shell>) -> AnyElement {
    let (narrow, known) = (shown.narrow, shown.known);
    let pages = pages(&shown, cx);
    let none = (!narrow && known && shown.none).then(|| {
        let muted = theme::current(cx).colors.muted;
        said(strings::NO_ADDRESS)
            .id("no-address")
            .test_support()
            .px(px(9.))
            .py(px(4.))
            .text_color(muted)
    });
    let wanted = px(if narrow { NARROW } else { WIDE });
    let width = transition("sidebar-width", wanted, curve(NORMAL), window, cx);
    div()
        .id("sidebar")
        .test_support()
        .w(width)
        // While it glides, what does not fit yet is cut.
        .when(width != wanted, gpui_kit::Styled::overflow_hidden)
        .flex_shrink_0()
        .min_h_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .children(pages)
        .children(shown.favorites)
        .child(heading(narrow, known, cx))
        .children(none)
        .child(shown.list)
        .into_any_element()
}

/// Whether `page` is what is on screen.
fn shows(shown: &Shown, page: Page) -> bool {
    shown.current == Some(page)
}

/// The entries above the addresses: the start page, the inbox of all of them, and what waits
/// for later, the drafts and the outbox while there is something in them.
fn pages(shown: &Shown, cx: &mut Context<Shell>) -> Vec<NavEntry> {
    let text = theme::current(cx).colors.text;
    let start = NavEntry::new(
        "nav-start",
        icon("start", text),
        strings::START,
        cx.listener(|this: &mut Shell, _, window, cx| this.show_start(window, cx)),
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
    .count(shown.unread)
    .current(shows(shown, Page::Inbox));
    let mut pages = vec![start, inbox];
    if shown.later > 0 || shown.page == Page::Later {
        let later = NavEntry::new(
            "nav-later",
            icon("later", text),
            strings::LATER,
            cx.listener(|this: &mut Shell, _, _, cx| this.show_later(cx)),
        )
        .icon_only(shown.narrow)
        .count(shown.later)
        .current(shows(shown, Page::Later));
        pages.push(later);
    }
    // The page stays reachable while it is on screen, also when the last draft is gone.
    if shown.drafts > 0 || shown.page == Page::Drafts {
        let drafts = NavEntry::new(
            "nav-drafts",
            icon("compose", text),
            strings::DRAFTS,
            cx.listener(|this: &mut Shell, _, _, cx| this.show_drafts(None, cx)),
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
