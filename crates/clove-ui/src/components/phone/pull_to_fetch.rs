//! Pulling a list down at its top asks for new mails.

use gpui_kit::{
    AnyElement, App, Bounds, DispatchPhase, ElementId, Entity, HitboxBehavior,
    InteractiveElement as _, IntoElement, ListState, ParentElement as _, Pixels, RenderOnce,
    ScrollEvent, SharedString, Styled as _, TouchPhase, Window, base::TestSupportExt as _, canvas,
    div, px,
};

use super::{buttons::Tap, sp};
use crate::theme;

/// How far the list has to be pulled.
const ENOUGH: f32 = 88.;

/// A list that can be pulled down.
#[derive(IntoElement)]
pub struct PullToFetch {
    id: ElementId,
    list: ListState,
    content: AnyElement,
    on_fetch: Tap,
}

impl PullToFetch {
    /// `content` draws the list that `list` is the state of.
    pub fn new(
        id: impl Into<ElementId>,
        list: ListState,
        content: impl IntoElement,
        on_fetch: Tap,
    ) -> Self {
        Self {
            id: id.into(),
            list,
            content: content.into_any_element(),
            on_fetch,
        }
    }
}

fn at_top(list: &ListState) -> bool {
    let top = list.logical_scroll_top();
    top.item_ix == 0 && top.offset_in_item <= px(0.)
}

fn watch(pulled: Entity<f32>, list: ListState, on_fetch: Tap) -> impl IntoElement {
    canvas(
        |bounds: Bounds<Pixels>, window: &mut Window, _: &mut App| {
            window.insert_hitbox(bounds, HitboxBehavior::Normal)
        },
        move |_, hitbox, window, _| {
            window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture || !hitbox.should_handle_scroll(window) {
                    return;
                }
                if event.touch_phase == TouchPhase::Ended {
                    let far = *pulled.read(cx) >= ENOUGH;
                    pulled.write(cx, 0.);
                    if far {
                        on_fetch(window, cx);
                    }
                    return;
                }
                let delta = event.delta.pixel_delta(window.line_height());
                if at_top(&list) && delta.y.abs() > delta.x.abs() {
                    let now = (*pulled.read(cx) + f32::from(delta.y)).max(0.);
                    pulled.write(cx, now);
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

impl RenderOnce for PullToFetch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let pulled = window.use_keyed_state(self.id.clone(), cx, |_, _| 0.0_f32);
        div()
            .id(self.id)
            .test_support()
            .relative()
            .size_full()
            .child(self.content)
            .child(watch(pulled, self.list, self.on_fetch))
    }
}

/// The quiet line that says new mails are on the way.
pub fn fetching_line(words: impl Into<SharedString>, cx: &App) -> AnyElement {
    div()
        .id("fetching")
        .test_support()
        .px(px(18.))
        .py(px(4.))
        .text_size(sp(14.))
        .text_color(theme::current(cx).colors.muted)
        .child(words.into())
        .into_any_element()
}
