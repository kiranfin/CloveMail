//! One value of the look: its name at the left, what changes it beside it.

use gpui_kit::{
    AnyElement, App, Div, FontWeight, ParentElement as _, SharedString, Styled as _, div, px,
};

use super::said;
use crate::theme;

/// A line above, the name in a column of its own and the control.
#[must_use]
pub fn look_row(label: impl Into<SharedString>, control: AnyElement, cx: &App) -> Div {
    div()
        .flex_shrink_0()
        .min_h(px(44.))
        .py(px(6.))
        .border_t_1()
        .border_color(theme::current(cx).colors.line)
        .flex()
        // A control that unfolds grows downwards, and the name stays beside its first line.
        .items_start()
        .child(
            line()
                .w(px(150.))
                .flex_shrink_0()
                .child(said(label).font_weight(FontWeight::MEDIUM)),
        )
        .child(line().flex_1().min_w_0().child(control))
}

/// A column that centers what is no higher than the first line of a row.
fn line() -> Div {
    div().min_h(px(32.)).flex().flex_col().justify_center()
}
