//! Small containers with a look of their own.

use gpui_kit::{
    AnyElement, App, BoxShadow, Div, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, div, point, px,
};

use crate::theme;

/// The raised surface of dialogs and of what is dragged.
pub fn floating(cx: &App) -> Div {
    let theme = theme::current(cx);
    let c = &theme.colors;
    div()
        .bg(c.panel)
        .border_1()
        .border_color(c.line)
        .rounded(px(theme.radii.dialog))
        .shadow(vec![BoxShadow {
            color: c.shadow.into(),
            offset: point(px(0.), px(14.)),
            blur_radius: px(40.),
            spread_radius: px(0.),
            inset: false,
        }])
        .occlude()
}

/// The surface of a panel without a heading, around what fills it.
pub fn surface(content: AnyElement, cx: &App) -> AnyElement {
    let theme = theme::current(cx);
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .rounded(px(theme.radii.panel))
        .bg(theme.colors.panel)
        .child(content)
        .into_any_element()
}
