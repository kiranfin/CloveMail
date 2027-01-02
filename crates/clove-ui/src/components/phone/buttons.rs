//! What is tapped on the phone: at least 44 high, without a hover.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, BoxShadow, Div, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, SharedString, Styled as _, Window, base::Button, div, point,
    prelude::FluentBuilder as _, px,
};

use super::sp;
use crate::{components::icon, theme};

/// What a tap calls.
pub type Tap = Rc<dyn Fn(&mut Window, &mut App)>;

/// The one shadow of everything that floats.
pub(super) fn float_shadow(cx: &App) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: theme::current(cx).colors.shadow.into(),
        offset: point(px(0.), px(4.)),
        blur_radius: px(18.),
        spread_radius: px(0.),
        inset: false,
    }]
}

/// Keeps a tap on `button` from also reaching what lies below it.
pub(super) fn covering(button: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .occlude()
        .child(button)
}

/// A floating surface in the shape of a pill.
pub fn pill(cx: &App) -> Div {
    div()
        .flex()
        .items_center()
        .rounded(px(28.))
        .bg(theme::current(cx).colors.float)
        .shadow(float_shadow(cx))
        .occlude()
}

/// A base for everything tapped: says `label` and calls `on_tap`.
pub(super) fn tappable(id: impl Into<ElementId>, label: SharedString, on_tap: Tap) -> Button {
    Button::new(id)
        .focusable(false)
        .accessibility_label(label)
        .on_click(move |_, window, cx| on_tap(window, cx))
}

/// A round button of `size` with a glyph, floating if `float`.
pub fn round_button(
    id: impl Into<ElementId>,
    glyph: &str,
    label: impl Into<SharedString>,
    size: f32,
    float: bool,
    on_tap: Tap,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let symbol = icon(glyph, c.text).size(px(20.));
    let button = tappable(id, label.into(), on_tap)
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(size / 2.))
        .when(float, |this| this.bg(c.float).shadow(float_shadow(cx)))
        .child(symbol);
    covering(button).into_any_element()
}

/// A button with a word, `primary` for the one that matters most.
pub fn wide_button(
    id: impl Into<ElementId>,
    glyph: Option<&str>,
    label: impl Into<SharedString>,
    primary: bool,
    on_tap: Tap,
    cx: &App,
) -> AnyElement {
    let label = label.into();
    let c = &theme::current(cx).colors;
    let (back, ink) = if primary {
        (c.primary, c.primary_ink)
    } else {
        (c.control, c.text)
    };
    let button = tappable(id, label.clone(), on_tap)
        .h(px(44.))
        .px(px(16.))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .rounded(px(22.))
        .bg(back)
        .text_color(ink)
        .text_size(sp(15.))
        .font_weight(FontWeight::MEDIUM)
        .children(glyph.map(|glyph| icon(glyph, ink).size(px(20.))))
        .child(label);
    covering(button).into_any_element()
}
