//! One line that is cut off where its room ends. The button of the toolkit sets lines as
//! high as the letters, which cuts what hangs below them, such as the tail of a "g".

use gpui_kit::{Div, Styled as _, div, px};

/// For text of the usual size.
#[must_use]
pub fn cut_line() -> Div {
    div().min_w_0().truncate().line_height(px(19.))
}

/// For small text.
#[must_use]
pub fn cut_small() -> Div {
    cut_line().line_height(px(17.))
}
