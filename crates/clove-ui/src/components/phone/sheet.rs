//! What menus and dialogs become on the phone: it rises from the lower edge.

use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _,
    base::TestSupportExt as _, div, px,
};

use super::{
    buttons::{Tap, float_shadow, tappable},
    sp,
};
use crate::{components::icon, theme};

/// A sheet named `title` with `lines`, over a veil that closes it. `low` is the room the
/// system needs at the lower edge.
pub fn sheet(
    title: impl Into<SharedString>,
    lines: Vec<AnyElement>,
    low: f32,
    on_close: Tap,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let grip = div()
        .mx_auto()
        .mb(px(8.))
        .w(px(32.))
        .h(px(4.))
        .rounded(px(2.))
        .bg(c.line_strong);
    let heading = div()
        .px(px(14.))
        .pb(px(6.))
        .text_size(sp(17.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(title.into());
    let body = div()
        .id("sheet")
        .test_support()
        .max_h(px(520.))
        .overflow_y_scroll()
        .children(lines);
    let rising = div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .pt(px(8.))
        .px(px(8.))
        .pb(px(low + 8.))
        .rounded_t(px(28.))
        .bg(c.float)
        .shadow(float_shadow(cx))
        .occlude()
        .child(grip)
        .child(heading)
        .child(body);
    let veil = div()
        .id("veil")
        .test_support()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .bg(c.veil)
        .occlude()
        .on_click(move |_, window, cx| on_close(window, cx));
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .child(veil)
        .child(rising)
        .into_any_element()
}

/// One line of a sheet; `chosen` marks the one in use.
pub fn sheet_line(
    id: impl Into<ElementId>,
    glyph: &str,
    label: impl Into<SharedString>,
    chosen: bool,
    on_tap: Tap,
    cx: &App,
) -> AnyElement {
    let label = label.into();
    let c = &theme::current(cx).colors;
    tappable(id, label.clone(), on_tap)
        .w_full()
        .h(px(52.))
        .px(px(14.))
        .flex()
        .items_center()
        .justify_start()
        .gap(px(14.))
        .rounded(px(18.))
        .text_size(sp(16.))
        .child(icon(glyph, c.text).size(px(20.)))
        .child(div().flex_1().child(label))
        .children(chosen.then(|| icon("check", c.accent).size(px(20.))))
        .into_any_element()
}

/// A line of a sheet with a second one below it, in the color of a warning if `warn` says so.
pub fn sheet_entry(
    id: impl Into<ElementId>,
    glyph: &str,
    (first, second): (SharedString, SharedString),
    warn: bool,
    on_tap: Tap,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let color = if warn { c.bad } else { c.text };
    let words = div()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .truncate()
                .text_size(sp(16.))
                .text_color(color)
                .child(first.clone()),
        )
        .child(
            div()
                .truncate()
                .text_size(sp(14.))
                .text_color(c.muted)
                .child(second),
        );
    tappable(id, first, on_tap)
        .w_full()
        .h(px(60.))
        .px(px(14.))
        .flex()
        .items_center()
        .justify_start()
        .gap(px(14.))
        .rounded(px(18.))
        .child(icon(glyph, color).size(px(20.)))
        .child(words)
        .into_any_element()
}
