//! The floating bar at the lower edge: the two places, the search and a new mail.

use gpui_kit::{
    AnyElement, App, FontWeight, IntoElement, ParentElement as _, SharedString, Styled as _, div,
    linear_color_stop, linear_gradient, prelude::FluentBuilder as _, px,
};

use super::{
    buttons::{Tap, covering, pill, round_button, tappable},
    sp,
};
use crate::{components::icon, theme};

/// How high the dock and everything in it is.
pub const DOCK_HEIGHT: f32 = 56.;

/// One of the places the dock switches between.
pub struct DockSwitch {
    /// Names it for tests.
    pub id: &'static str,
    /// What it says.
    pub label: SharedString,
    /// A number beside it, empty for none.
    pub count: SharedString,
    /// Whether the user is there.
    pub current: bool,
    /// Goes there.
    pub on_tap: Tap,
}

fn place(entry: DockSwitch, cx: &App) -> impl IntoElement + use<> {
    let c = &theme::current(cx).colors;
    let count = (!entry.count.is_empty()).then(|| {
        div()
            .text_size(sp(13.))
            .text_color(c.accent)
            .child(entry.count)
    });
    tappable(entry.id, entry.label.clone(), entry.on_tap)
        .flex_auto()
        .h(px(48.))
        .px(px(15.))
        .flex()
        .justify_center()
        .items_center()
        .gap(px(6.))
        .rounded(px(24.))
        .text_size(sp(15.))
        .when(entry.current, |this| {
            this.bg(c.selection).font_weight(FontWeight::SEMIBOLD)
        })
        .child(entry.label)
        .children(count)
}

/// The dock with the two places, the search and the button for a new mail.
pub fn dock(
    places: [DockSwitch; 2],
    search: (SharedString, Tap),
    compose: (SharedString, Tap),
    cx: &App,
) -> impl IntoElement + use<> {
    let c = &theme::current(cx).colors;
    // The switch takes the room, so that a wider phone shows no gap between the round buttons.
    let switch = pill(cx)
        .flex_1()
        .min_w_0()
        .h(px(DOCK_HEIGHT))
        .px(px(4.))
        .children(places.map(|entry| place(entry, cx)));
    let new_mail = tappable("dock-compose", compose.0, compose.1)
        .size(px(DOCK_HEIGHT))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(DOCK_HEIGHT / 2.))
        .bg(c.primary)
        .child(icon("compose", c.primary_ink).size(px(22.)));
    let find = round_button(
        "dock-search",
        "search",
        search.0,
        DOCK_HEIGHT,
        true,
        search.1,
        cx,
    );
    div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(switch)
        .child(find)
        .child(covering(new_mail))
}

/// Where the dock floats: above the lower edge, over content that fades out behind it.
pub fn dock_area(content: impl IntoElement, low: f32, cx: &App) -> AnyElement {
    let panel = theme::current(cx).colors.panel;
    let gone = gpui_kit::Rgba { a: 0., ..panel };
    let fade = linear_gradient(
        180.,
        linear_color_stop(gone, 0.),
        linear_color_stop(panel, 0.65),
    );
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .pt(px(28.))
        .px(px(14.))
        .pb(px(low + 8.))
        .bg(fade)
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(content)
        .into_any_element()
}
