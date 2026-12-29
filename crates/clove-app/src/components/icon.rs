//! Glyphs in the chosen icon style, and the words that explain a button without any.

use std::sync::atomic::{AtomicU8, Ordering};

use clove_core::IconStyle;
use gpui_kit::{
    AnyView, App, Rgba, SharedString, Styled as _, Svg, Window, component::tooltip::Tooltip, px,
    svg,
};

/// One value for the whole program, like the language: every window draws the same glyphs.
static STYLE: AtomicU8 = AtomicU8::new(0);

/// Changes how glyphs are drawn from now on.
pub(crate) fn set_icon_style(style: IconStyle) {
    STYLE.store(style as u8, Ordering::Relaxed);
}

fn style() -> IconStyle {
    let stored = STYLE.load(Ordering::Relaxed);
    let mut styles = IconStyle::ALL.into_iter();
    styles
        .find(|&style| style as u8 == stored)
        .unwrap_or_default()
}

/// Where the glyph `name` in the chosen style is found among the assets.
pub(super) fn glyph_path(name: &str) -> SharedString {
    crate::assets::glyph_path(style(), name).into()
}

/// The glyph `name` in the size every line of the app uses.
#[must_use]
pub fn icon(name: &str, color: Rgba) -> Svg {
    svg()
        .path(glyph_path(name))
        .size(px(16.))
        .flex_shrink_0()
        .text_color(color)
}

/// A tooltip saying `text`.
pub(super) fn hint(text: SharedString) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |window, cx| {
        Tooltip::new(text.clone())
            .text_size(px(12.))
            .build(window, cx)
    }
}
