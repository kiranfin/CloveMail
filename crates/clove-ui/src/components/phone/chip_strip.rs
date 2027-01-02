//! The addresses as one tap each, above the mails.

use gpui_kit::{
    App, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Rgba, SharedString,
    StatefulInteractiveElement as _, Styled as _, div, prelude::FluentBuilder as _, px,
};

use super::{
    buttons::{Tap, tappable},
    sp,
};
use crate::{components::icon, theme};

/// One chip.
pub struct Chip {
    /// What it says.
    pub label: SharedString,
    /// The sign of an address with its color.
    pub mark: Option<(&'static str, Rgba)>,
    /// The number of unread mails, empty for none.
    pub count: SharedString,
    /// Whether it is chosen.
    pub current: bool,
    /// Chooses it.
    pub on_tap: Tap,
}

fn chip((at, chip): (usize, Chip), cx: &App) -> impl IntoElement + use<> {
    let c = &theme::current(cx).colors;
    let count = (!chip.count.is_empty()).then(|| {
        div()
            .text_size(sp(13.))
            .text_color(c.muted)
            .child(chip.count)
    });
    tappable(("chip", at), chip.label.clone(), chip.on_tap)
        .h(px(40.))
        .flex_shrink_0()
        .px(px(14.))
        .flex()
        .items_center()
        .gap(px(7.))
        .rounded(px(20.))
        .bg(if chip.current { c.selection } else { c.control })
        .text_size(sp(15.))
        .when(chip.current, |this| this.font_weight(FontWeight::SEMIBOLD))
        .children(
            chip.mark
                .map(|(glyph, color)| icon(glyph, color).size(px(17.))),
        )
        .child(chip.label)
        .children(count)
}

/// A row of chips that a finger moves sideways.
pub fn chip_strip(chips: Vec<Chip>, cx: &App) -> impl IntoElement + use<> {
    let chips: Vec<_> = chips.into_iter().enumerate().map(|c| chip(c, cx)).collect();
    div()
        .id("chip-strip")
        .w_full()
        .flex()
        .gap(px(8.))
        .px(px(18.))
        .pt(px(12.))
        .pb(px(10.))
        .overflow_x_scroll()
        .children(chips)
}
