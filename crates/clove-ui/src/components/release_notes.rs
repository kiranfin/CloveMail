//! Release notes as they are shown: paragraphs and points, with code set apart. The words
//! come from the net, so they are cleaned like every other text from outside. Cleaning keeps
//! every place where it was, so the places of code still fit.

use clove_core::release::NoteBlock;
use gpui_kit::{
    AnyElement, App, ElementId, HighlightStyle, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Styled as _, StyledText, div, px,
};

use super::{said::told, shown::shown_lines};
use crate::theme;

/// The blocks of notes below each other.
pub fn release_notes(blocks: &[NoteBlock], cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    let (code, dot_color) = (c.control_hover, c.muted);
    let lines = blocks.iter().enumerate().map(|(index, block)| {
        let words = shown_lines(block.text.clone().into());
        let marked = block.code.iter().map(|range| {
            let style = HighlightStyle {
                background_color: Some(code.into()),
                ..HighlightStyle::default()
            };
            (range.clone(), style)
        });
        let styled = StyledText::new(words.clone()).with_highlights(marked.collect::<Vec<_>>());
        let text = told(div().id(ElementId::from(("release-note", index))), words).child(styled);
        if !block.point {
            return text.into_any_element();
        }
        let dot = div()
            .flex_shrink_0()
            .mt(px(7.))
            .size(px(4.))
            .rounded(px(2.))
            .bg(dot_color);
        let text = text.flex_1().min_w_0();
        div()
            .flex()
            .gap(px(9.))
            .pl(px(3.))
            .child(dot)
            .child(text)
            .into_any_element()
    });
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .children(lines)
        .into_any_element()
}
