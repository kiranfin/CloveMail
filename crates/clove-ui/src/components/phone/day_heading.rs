//! The day above the mails that came on it.

use gpui_kit::{
    AnyElement, App, FontWeight, IntoElement, ParentElement as _, SharedString, Styled as _, div,
    px,
};

use super::sp;
use crate::theme;

/// The heading of a day, in line with the words of the rows below.
pub fn day_heading(words: impl Into<SharedString>, cx: &App) -> AnyElement {
    div()
        .pt(px(16.))
        .pb(px(4.))
        .pl(px(71.))
        .pr(px(18.))
        .text_size(sp(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::current(cx).colors.muted)
        .child(words.into())
        .into_any_element()
}
