//! What dialogs and modals share: the dimmed window, the card with its title and cross, the
//! keyboard that stays inside, and Escape.

use std::{rc::Rc, sync::Arc, time::Duration};

use gpui_kit::{
    AnyElement, App, Div, ElementId, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    base::{FocusTrapElement as _, TestSupportExt as _},
    div,
    prelude::FluentBuilder as _,
    px,
};

use super::{IconButton, arrived};
use crate::{strings, theme};

/// How far a card rises while it appears.
const RISE: f32 = 28.;

pub(super) type CancelHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Puts `card`, which has its content already, over the dimmed window as the dialog `title`.
/// Every card on screen needs a `focus` of its own.
pub(super) fn framed(
    card: Div,
    title: SharedString,
    focus: &FocusHandle,
    on_cancel: CancelHandler,
    takes: Duration,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let part =
        |name: &'static str| ElementId::NamedChild(Arc::new(ElementId::from(focus)), name.into());
    let shown = arrived(part("arrive"), takes, window, cx);
    let veil = theme::current(cx).colors.veil;
    // To a screen reader the card is a dialog of this name, which holds the rest back.
    // The card rises the last pixels into its place.
    let card = card.when(shown < 1., |card| {
        card.relative().top(px(RISE * (1. - shown)))
    });
    let card = card
        .id(part("card"))
        .role(Role::Dialog)
        .aria_label(title)
        .a11y_synthetic_children(|card| card.parent_node().set_modal());
    div()
        .absolute()
        .inset_0()
        .p(px(20.))
        .flex()
        .items_center()
        .justify_center()
        .bg(veil)
        .opacity(shown)
        .occlude()
        .capture_key_down(move |event, window, cx| {
            if event.keystroke.key == "escape" {
                cx.stop_propagation();
                on_cancel(window, cx);
            }
        })
        .child(card)
        .focus_trap(ElementId::from(focus), focus)
        .into_any_element()
}

/// The title and the cross, under the names `title_id` and `close_id`.
pub(super) fn heading(
    (title_id, close_id): (&'static str, &'static str),
    title: SharedString,
    on_close: CancelHandler,
) -> Div {
    let close = IconButton::new(close_id, "close", strings::CLOSE, move |_, window, cx| {
        on_close(window, cx);
    })
    .last_in_tab_order();
    let named = div()
        .id(title_id)
        .test_support()
        .role(Role::Heading)
        .aria_label(title.clone())
        .flex_1()
        .min_w_0()
        .truncate()
        .text_size(px(15.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(title);
    div()
        .h(px(48.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .pl(px(20.))
        .pr(px(10.))
        .child(named)
        .child(close)
}
