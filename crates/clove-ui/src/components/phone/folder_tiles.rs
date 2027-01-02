//! The folders every address has, as tiles three in a row.

use gpui_kit::{
    App, FontWeight, IntoElement, ParentElement as _, Rgba, SharedString, Styled as _, div, px,
};

use super::{
    buttons::{Tap, tappable},
    gestures::on_long_press,
    sp,
};
use crate::{components::icon, theme};

/// One folder.
pub struct FolderTile {
    /// Its glyph.
    pub glyph: &'static str,
    /// Its name.
    pub label: SharedString,
    /// How many mails in it are new, empty for none.
    pub count: SharedString,
    /// Opens it.
    pub on_tap: Tap,
    /// Shows what can be done with it.
    pub on_menu: Tap,
}

fn tile((at, tile): (usize, FolderTile), color: Rgba, cx: &App) -> impl IntoElement + use<> {
    let c = &theme::current(cx).colors;
    let count = (!tile.count.is_empty()).then(|| {
        div()
            .text_size(sp(13.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(tile.count)
    });
    let sign = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(icon(tile.glyph, color).size(px(20.)))
        .children(count);
    let words = div().text_size(sp(13.)).child(tile.label.clone());
    let button = tappable(("tile", at), tile.label, tile.on_tap)
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(3.))
        .child(sign)
        .child(words);
    div()
        .relative()
        .w(px(84.))
        .h(px(60.))
        .rounded(px(14.))
        .bg(c.panel)
        .child(button)
        .child(on_long_press(tile.on_menu))
}

/// The tiles of one address, whose signs have its `color`.
pub fn folder_tiles(tiles: Vec<FolderTile>, color: Rgba, cx: &App) -> impl IntoElement + use<> {
    let tiles: Vec<_> = tiles
        .into_iter()
        .enumerate()
        .map(|entry| tile(entry, color, cx))
        .collect();
    div().flex().flex_wrap().gap(px(6.)).children(tiles)
}
