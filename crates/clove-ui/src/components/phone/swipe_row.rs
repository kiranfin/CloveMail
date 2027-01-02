//! A row that a finger moves aside: to the right for one thing, to the left for another.

use gpui_kit::{
    AnyElement, App, Bounds, DispatchPhase, ElementId, Entity, FontWeight, HitboxBehavior,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, RenderOnce, Rgba,
    ScrollEvent, SharedString, Styled as _, TouchPhase, Window, base::TestSupportExt as _, canvas,
    div, prelude::FluentBuilder as _, px,
};

use super::{buttons::Tap, sp};
use crate::{components::icon, theme};

/// How far a row has to be moved for something to happen.
const ENOUGH: f32 = 96.;

/// What a swipe to one side does.
pub struct SwipeSide {
    /// The glyph behind the row.
    pub glyph: &'static str,
    /// The word behind the row.
    pub label: SharedString,
    /// Whether it destroys something, which colors it.
    pub danger: bool,
    /// Does it.
    pub run: Tap,
}

/// A row with something behind it on both sides.
#[derive(IntoElement)]
pub struct SwipeRow {
    id: ElementId,
    content: AnyElement,
    right: SwipeSide,
    left: SwipeSide,
}

impl SwipeRow {
    /// `right` happens when the row is moved to the right, `left` to the left.
    pub fn new(
        id: impl Into<ElementId>,
        content: impl IntoElement,
        right: SwipeSide,
        left: SwipeSide,
    ) -> Self {
        Self {
            id: id.into(),
            content: content.into_any_element(),
            right,
            left,
        }
    }
}

fn behind(side: &SwipeSide, toward_right: bool, cx: &App) -> impl IntoElement + use<> {
    let c = &theme::current(cx).colors;
    let color = if side.danger { c.bad } else { c.ok };
    let tint = Rgba { a: 0.2, ..color };
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(20.))
        .when(!toward_right, gpui_kit::Styled::justify_end)
        .bg(tint)
        .text_size(sp(15.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(icon(side.glyph, c.text).size(px(22.)))
        .child(side.label.clone())
}

/// Follows the finger. The list below only moves up and down, so the two do not meet.
fn follow(moved: Entity<f32>, right: Tap, left: Tap) -> impl IntoElement {
    canvas(
        |bounds: Bounds<Pixels>, window: &mut Window, _: &mut App| {
            window.insert_hitbox(bounds, HitboxBehavior::Normal)
        },
        move |_, hitbox, window, _| {
            window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble || !hitbox.should_handle_scroll(window) {
                    return;
                }
                let delta = event.delta.pixel_delta(window.line_height());
                let before = *moved.read(cx);
                if event.touch_phase == TouchPhase::Ended {
                    moved.update(cx, |moved, cx| {
                        *moved = 0.;
                        cx.notify();
                    });
                    if before >= ENOUGH {
                        right(window, cx);
                    } else if before <= -ENOUGH {
                        left(window, cx);
                    }
                } else if delta.x.abs() > delta.y.abs() || before != 0. {
                    moved.update(cx, |moved, cx| {
                        *moved += f32::from(delta.x);
                        cx.notify();
                    });
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

impl RenderOnce for SwipeRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let moved = window.use_keyed_state(self.id.clone(), cx, |_, _| 0.0_f32);
        let offset = *moved.read(cx);
        let panel = theme::current(cx).colors.panel;
        let under = (offset != 0.).then(|| {
            let side = if offset > 0. { &self.right } else { &self.left };
            behind(side, offset > 0., cx)
        });
        let follower = follow(moved, self.right.run, self.left.run);
        div()
            .id(self.id)
            .test_support()
            .relative()
            .w_full()
            .overflow_hidden()
            .children(under)
            .child(
                div()
                    .relative()
                    .left(px(offset))
                    .when(offset != 0., |this| this.bg(panel))
                    .child(self.content),
            )
            .child(follower)
    }
}
