//! The small picture in front of the name of a mail provider, in one color like every glyph.

use clove_core::mail::Provider;
use gpui_kit::{
    AnyElement, App, FontWeight, IntoElement as _, ParentElement as _, Styled as _, div, px, svg,
};

use super::icon::icon;
use crate::theme;

const SIZE: f32 = 18.;
/// A wide word in a square drawing is far less high than the drawing.
const WORD: f32 = 32.;

/// `None` stands for finding the provider from the address.
#[must_use]
pub fn provider_mark(provider: Option<Provider>, cx: &App) -> AnyElement {
    let color = theme::current(cx).colors.text;
    // Every mark takes the same height, so that the names below stand in one line.
    let sized = |path: &'static str, size: f32| {
        let drawing = svg()
            .path(path)
            .size(px(size))
            .flex_shrink_0()
            .text_color(color);
        div()
            .h(px(SIZE))
            .flex()
            .items_center()
            .child(drawing)
            .into_any_element()
    };
    let logo = |path| sized(path, SIZE);
    // No logo that may be shipped: the first letter of the name.
    let letter = |letter: &'static str| {
        div()
            .h(px(SIZE))
            .flex()
            .items_center()
            .text_size(px(15.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(letter)
            .into_any_element()
    };
    let glyph = |name| icon(name, color).size(px(SIZE)).into_any_element();
    match provider {
        None => glyph("search"),
        Some(Provider::Gmail) => logo("provider-logos/google.svg"),
        Some(Provider::Microsoft) => letter("M"),
        Some(Provider::Gmx) => sized("provider-logos/gmx.svg", WORD),
        Some(Provider::WebDe) => logo("provider-logos/webdotde.svg"),
        Some(Provider::ICloud) => logo("provider-logos/icloud.svg"),
        Some(Provider::Yahoo) => letter("Y"),
        Some(Provider::TOnline) => logo("provider-logos/deutschetelekom.svg"),
        Some(Provider::Other) => glyph("more"),
    }
}
