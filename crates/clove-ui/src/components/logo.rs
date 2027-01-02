//! The app icon, as the title bar shows it.

use gpui_kit::{Img, Styled as _, img, px};

/// The small drawing of the app icon, `size` pixels high and wide. Its colors are those
/// Windows shows too, whatever the scheme.
#[must_use]
pub fn logo(size: f32) -> Img {
    img("app-icon/clove-mail-small.svg")
        .size(px(size))
        .flex_shrink_0()
}
