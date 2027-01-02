//! A question that deserves a closer look: an icon beside a heading and what explains it.

use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    base::TestSupportExt as _, div, px,
};

use super::{icon::icon, said::announced, shown::shown_lines};
use crate::theme;

/// What the icon says about the question.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageKind {
    /// Something to decide.
    Question,
    /// Something may be wrong.
    Warning,
}

/// `heading` and `blocks` below it, with the icon of `kind` on the left.
pub fn message(
    kind: MessageKind,
    heading: impl Into<SharedString>,
    blocks: Vec<AnyElement>,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    // One of each can stand in a dialog, so their headings have names of their own.
    let (name, color, heading_id) = match kind {
        MessageKind::Question => ("info", c.accent, "help-heading"),
        MessageKind::Warning => ("warn", c.important, "message-heading"),
    };
    let heading = shown_lines(heading.into());
    let named: SharedString = format!("message-{heading}").into();
    let text = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child({
            let title = div()
                .id(heading_id)
                .test_support()
                .role(Role::Heading)
                .aria_label(heading.clone())
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(heading);
            match kind {
                MessageKind::Warning => announced(title),
                MessageKind::Question => title,
            }
        })
        .children(blocks);
    // A dialog can ask two things at once, so each has ids of its own.
    div()
        .id(ElementId::Name(named))
        .flex()
        .flex_shrink_0()
        .gap(px(14.))
        .child(icon(name, color).size(px(28.)))
        .child(text)
        .into_any_element()
}
