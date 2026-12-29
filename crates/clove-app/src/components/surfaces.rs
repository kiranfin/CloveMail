//! Small containers with a look of their own.

use gpui_kit::{App, BoxShadow, Div, InteractiveElement as _, Styled as _, div, point, px};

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
