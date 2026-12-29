//! The panel on the left: the start page and, later, the addresses with their folders.

use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement as _, ParentElement as _, Styled as _,
    base::TestSupportExt as _, div, prelude::FluentBuilder as _, px,
};

use super::ToggleSidebar;
use crate::{
    components::{IconButton, NavEntry, icon, said},
    strings, theme,
};

/// Width with names, and folded to icons.
const WIDE: f32 = 196.;
const NARROW: f32 = 42.;

/// The side panel, `narrow` when folded to icons.
pub(super) fn side_panel(narrow: bool, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    let start = NavEntry::new(
        "nav-start",
        icon("start", c.text),
        strings::START,
        // The start page is the only page so far, and it is on screen.
        |_, _, _| {},
    )
    .icon_only(narrow)
    .current(true);
    let label = if narrow {
        strings::SIDEBAR_WIDE
    } else {
        strings::SIDEBAR_NARROW
    };
    let fold = IconButton::new("fold-sidebar", "panel", label, |_, window, cx| {
        window.dispatch_action(Box::new(ToggleSidebar), cx);
    });
    let heading = div()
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
                .text_color(c.muted);
            this.child(title)
        })
        .child(fold);
    let none = (!narrow).then(|| {
        said(strings::NO_ADDRESS)
            .px(px(9.))
            .py(px(4.))
            .text_color(c.muted)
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
        .child(heading)
        .children(none)
        .into_any_element()
}
