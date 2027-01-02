//! The row at the end of a list while its next rows come in: three dots that light up one
//! after the other.

use std::time::Duration;

use gpui_kit::{
    Animation, AnimationExt as _, App, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, Styled as _, Window, base::TestSupportExt as _, div, px,
};

use super::{MAIL_ROW, told};
use crate::theme;

/// How long the light takes once through the dots.
const ROUND: Duration = Duration::from_millis(900);
/// How faint a dot gets.
const FAINT: f32 = 0.25;

/// As high as a mail row, so that a list can hold it as one of its rows.
#[derive(IntoElement)]
pub struct LoadingRow {
    label: SharedString,
}

impl LoadingRow {
    /// `label` is what a screen reader says, as the dots say nothing.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
        }
    }
}

impl RenderOnce for LoadingRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let accent = theme::current(cx).colors.accent;
        let dot = move |at: u8| {
            let lag = f32::from(at) / 5.;
            let round = Animation::new(ROUND).repeat();
            div().size(px(6.)).rounded_full().bg(accent).with_animation(
                ("loading-dot", usize::from(at)),
                round,
                move |dot, turn| {
                    // 1 while the light is on this dot, 0 half a round away from it.
                    let near = f32::midpoint(((turn - lag) * std::f32::consts::TAU).cos(), 1.);
                    dot.opacity(FAINT + (1. - FAINT) * near)
                },
            )
        };
        let row = div()
            .id("mail-loading")
            .h(px(MAIL_ROW))
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .children((0..3).map(dot));
        told(row, self.label).test_support()
    }
}
