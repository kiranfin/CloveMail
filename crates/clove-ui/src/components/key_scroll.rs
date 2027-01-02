//! Scrolling a page that has the keyboard with the arrow and page keys.

use gpui_kit::{ScrollHandle, point, px};

/// How far an arrow key moves.
const LINE: f32 = 60.;
/// How much of what is on screen a page key moves, so that a bit stays to read on from.
const PAGE: f32 = 0.9;

/// Moves `scroll` as `key` asks. `false` for a key that does not scroll.
#[must_use]
pub fn scroll_by_key(scroll: &ScrollHandle, key: &str) -> bool {
    let at = scroll.offset();
    let most = scroll.max_offset().y;
    let page = scroll.bounds().size.height * PAGE;
    let wanted = match key {
        "up" => at.y + px(LINE),
        "down" => at.y - px(LINE),
        "pageup" => at.y + page,
        "pagedown" => at.y - page,
        "home" => px(0.),
        "end" => -most,
        _ => return false,
    };
    scroll.set_offset(point(at.x, wanted.max(-most).min(px(0.))));
    true
}
