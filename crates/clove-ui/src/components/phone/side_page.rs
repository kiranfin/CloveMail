//! The page that glides to the right and uncovers the side panel below it.

use gpui_kit::{
    AnyElement, App, BoxShadow, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window,
    base::TestSupportExt as _, div, point, prelude::FluentBuilder as _, px,
};

use super::buttons::Tap;
use crate::{
    components::{NORMAL, curve},
    theme,
};
use gpui_kit::base::motion::Presence;

/// How far the page glides.
pub const SIDE_WIDTH: f32 = 292.;

/// `page` over `side`. While `open`, the page stands to the right, and a tap on it calls
/// `on_close`.
pub fn side_page(
    open: bool,
    side: AnyElement,
    page: AnyElement,
    on_close: Tap,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let presence = Presence::new(ElementId::from("side-page"), open).transition(curve(NORMAL));
    let sample = presence.sample(window, cx);
    let progress = sample.progress;
    let shown = open || progress > 0.;
    let c = &theme::current(cx).colors;
    let shadow = vec![BoxShadow {
        color: c.shadow.into(),
        offset: point(px(0.), px(0.)),
        blur_radius: px(40.),
        spread_radius: px(0.),
        inset: false,
    }];
    let shut = open.then(|| {
        div()
            .id("side-shut")
            .test_support()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .on_click(move |_, window, cx| on_close(window, cx))
    });
    let moved = div()
        .id("moved-page")
        .test_support()
        .absolute()
        .top_0()
        .bottom_0()
        .w_full()
        .left(px(SIDE_WIDTH * progress))
        .bg(c.panel)
        .when(shown, |this| {
            this.rounded(px(32.)).overflow_hidden().shadow(shadow)
        })
        .child(page)
        .children(shut);
    div()
        .relative()
        .size_full()
        .overflow_hidden()
        .bg(c.bg)
        .children(shown.then_some(side))
        .child(moved)
}
