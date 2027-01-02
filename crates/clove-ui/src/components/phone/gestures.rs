//! Gestures of a finger that the toolkit hands on as events of the window.

use gpui_kit::{
    App, Bounds, DispatchPhase, HitboxBehavior, IntoElement, LongPressEvent, Pixels, Styled as _,
    TouchPhase, Window, canvas,
};

use super::buttons::Tap;

/// An invisible layer over its parent that calls `on_press` when a finger rests on it.
pub fn on_long_press(on_press: Tap) -> impl IntoElement {
    canvas(
        |bounds: Bounds<Pixels>, window: &mut Window, _: &mut App| {
            window.insert_hitbox(bounds, HitboxBehavior::Normal)
        },
        move |_, hitbox, window, _| {
            window.on_mouse_event(move |event: &LongPressEvent, phase, window, cx| {
                let started = event.phase == TouchPhase::Started;
                let ours = phase == DispatchPhase::Bubble && started && hitbox.is_hovered(window);
                if ours && !window.default_prevented() {
                    // Claimed, so that lifting the finger is no tap.
                    window.prevent_default();
                    on_press(window, cx);
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}
