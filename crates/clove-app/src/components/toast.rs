//! A short word about something that just happened.

use gpui_kit::{
    AnyElement, App, BoxShadow, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _,
    div, point, px,
};

use super::shown::shown_lines;
use crate::theme;

/// A card with `text`, and a button if there is something to do about it.
pub fn toast(
    id: &'static str,
    text: impl Into<SharedString>,
    action: Option<AnyElement>,
    cx: &App,
) -> AnyElement {
    let theme = theme::current(cx);
    let c = &theme.colors;
    let shadow = BoxShadow {
        color: c.shadow.into(),
        offset: point(px(0.), px(8.)),
        blur_radius: px(22.),
        spread_radius: px(0.),
        inset: false,
    };
    let text = shown_lines(text.into());
    div()
        .id(id)
        .test_support()
        .role(Role::Status)
        .aria_label(text.clone())
        // A click on it is not one on what lies below.
        .occlude()
        .max_w(gpui_kit::relative(0.8))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(6.))
        .px(px(14.))
        .py(px(9.))
        .rounded(px(theme.radii.menu))
        .bg(c.float)
        .border_1()
        .border_color(c.line)
        .shadow(vec![shadow])
        .child(div().min_w_0().child(text))
        .children(action.map(|action| div().flex_shrink_0().ml(px(6.)).child(action)))
        .into_any_element()
}

/// How far above the lower edge toasts stand.
pub const TOASTS_LOW: f32 = 36.;
/// The same over a composer, clear of its format bar and one row of attached files.
pub const TOASTS_OVER_COMPOSER: f32 = 96.;

/// The toasts `above` the lower edge of the parent, the last one lowest, so that none hides
/// another.
pub fn toasts(cards: impl IntoIterator<Item = AnyElement>, above: f32) -> AnyElement {
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(above))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.))
        .children(cards)
        .into_any_element()
}
