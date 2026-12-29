//! The mark of an address: its sign in its color.

use clove_core::mail::{AddressColor, AddressSymbol};
use gpui_kit::{App, Rgba, Svg};

use super::icon::icon;
use crate::theme;

/// The color of an address in the current theme.
#[must_use]
pub fn address_color(color: AddressColor, cx: &App) -> Rgba {
    let palette = &theme::current(cx).colors;
    let mut all = AddressColor::ALL.into_iter().zip(palette.addresses());
    all.find_map(|(known, shown)| (known == color).then_some(shown))
        .unwrap_or(palette.text)
}

/// The name of the glyph of a sign.
#[must_use]
pub const fn symbol_glyph(symbol: AddressSymbol) -> &'static str {
    match symbol {
        AddressSymbol::Home => "start",
        AddressSymbol::Study => "cap",
        AddressSymbol::Code => "code",
        AddressSymbol::Work => "suitcase",
        AddressSymbol::Club => "leaf",
        AddressSymbol::Star => "star",
        AddressSymbol::Folder => "folder",
    }
}

/// The mark as it stands in front of a name.
#[must_use]
pub fn address_mark(symbol: AddressSymbol, color: AddressColor, cx: &App) -> Svg {
    icon(symbol_glyph(symbol), address_color(color, cx))
}
