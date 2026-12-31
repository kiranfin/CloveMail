//! Text that a screen reader reads as well. A string in a view is only drawn: it has to
//! have a role to be told of.

use std::panic::Location;

use gpui_kit::{
    AnyElement, Div, ElementId, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Role, SharedString, Stateful, StatefulInteractiveElement, Styled as _, accesskit::Live, div,
};

use super::shown::shown_lines;

/// A block of `text` that is read too. Its id comes from the place that asks for it and
/// from the text; only rows made in a loop that can say the same need ids of their own
/// around it.
#[track_caller]
pub fn said(text: impl Into<SharedString>) -> Stateful<Div> {
    let text = shown_lines(text.into());
    let at = Location::caller();
    let id = format!("said-{}-{}-{text}", at.line(), at.column());
    told(div().id(ElementId::Name(id.into())), text.clone()).child(text)
}

/// Has a screen reader say `block` when it appears and when its name changes, without
/// moving there. It needs a role.
pub fn announced<E: StatefulInteractiveElement>(block: E) -> E {
    block.a11y_synthetic_children(|node| node.parent_node().set_live(Live::Polite))
}

/// Says `text` once without showing it. Another `number` says the same words anew.
#[must_use]
pub fn announcement(number: u64, text: impl Into<SharedString>) -> AnyElement {
    let block = div()
        .id(("announcement", number))
        .absolute()
        .size_0()
        .overflow_hidden();
    announced(told(block, text)).into_any_element()
}

/// Tells a screen reader `text` for `block`, which draws it in parts of its own.
pub fn told(block: Stateful<Div>, text: impl Into<SharedString>) -> Stateful<Div> {
    let text = shown_lines(text.into());
    // Windows names a plain text by its value, the others go by the label.
    block
        .role(Role::Label)
        .aria_label(text.clone())
        .aria_value(text)
}
