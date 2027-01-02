//! The blind comparison: "A" and "B" are the old and the new pacing, in an order that is
//! drawn at every start and shown only when asked.

use gpui::{
    AnyElement, Entity, InteractiveElement as _, IntoElement as _, MouseButton,
    ParentElement as _, Styled as _, div, px,
};

use crate::{screen::Screen, theme::Theme};

/// The fixes that count as the new pacing; decided by the measurements.
const NEW: u8 = 1 | 2 | 4;

pub struct Blind {
    new_is_b: bool,
    chosen: Option<usize>,
}

impl Blind {
    pub fn new() -> Self {
        let nanos = std::time::UNIX_EPOCH
            .elapsed()
            .map_or(0, |since| since.subsec_nanos());
        Self {
            new_is_b: (nanos / 1000) % 2 == 0,
            chosen: None,
        }
    }

    pub fn choose(&mut self, side: usize) {
        self.chosen = Some(side);
        let fixes = if (side == 1) == self.new_is_b { NEW } else { 0 };
        #[cfg(target_os = "android")]
        gpui_mobile::android::trial::set_fixes(fixes);
        log::info!("side {side} chosen, fixes {fixes}");
    }

    pub fn buttons(&self, theme: &Theme, top: f32, screen: Entity<Screen>) -> AnyElement {
        let c = &theme.colors;
        let button = |side: usize, name: &'static str| {
            let screen = screen.clone();
            div()
                .w(px(44.))
                .h(px(44.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(if self.chosen == Some(side) {
                    c.selection
                } else {
                    c.float
                })
                .child(name)
                .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                    screen.update(cx, |this, cx| this.choose(side, cx));
                })
        };
        div()
            .absolute()
            .top(px(top + 8.))
            .right(px(14.))
            .flex()
            .gap(px(6.))
            .child(button(0, "A"))
            .child(button(1, "B"))
            .into_any_element()
    }
}
