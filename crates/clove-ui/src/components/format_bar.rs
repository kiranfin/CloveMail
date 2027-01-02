//! The buttons below the text of a mail: formatting, and the look at the result.

use std::rc::Rc;

use clove_core::compose::Format;
use gpui_kit::{App, IntoElement, ParentElement as _, Styled as _, Window, div, px};

use super::IconButton;
use crate::strings;

type FormatHandler = Rc<dyn Fn(Format, &mut Window, &mut App)>;

const BUTTONS: [(&str, &str, Format, strings::Text); 5] = [
    ("format-bold", "bold", Format::Bold, strings::BOLD),
    ("format-italic", "italic", Format::Italic, strings::ITALIC),
    ("format-list", "list", Format::List, strings::LIST),
    ("format-link", "link", Format::Link, strings::LINK),
    ("format-quote", "quote", Format::Quote, strings::QUOTE),
];

/// `previewing` dims the buttons that change text, as there is none to see then.
pub fn format_bar(
    previewing: bool,
    on_format: impl Fn(Format, &mut Window, &mut App) + 'static,
    on_preview: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let on_format: FormatHandler = Rc::new(on_format);
    let buttons = BUTTONS.map(|(id, glyph, format, label)| {
        let act = Rc::clone(&on_format);
        IconButton::new(id, glyph, label, move |_, window, cx| {
            act(format, window, cx);
        })
        .enabled(!previewing)
    });
    let preview = IconButton::new(
        "format-preview",
        "eye",
        strings::PREVIEW,
        move |_, window, cx| on_preview(window, cx),
    )
    .pressed(previewing);
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .children(buttons)
        .child(div().w(px(8.)))
        .child(preview)
}
