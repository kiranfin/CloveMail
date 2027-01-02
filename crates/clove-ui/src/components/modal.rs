//! A large card over the dimmed window, for what is a page of its own but leaves the one
//! below where it is.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, FocusHandle, IntoElement, ParentElement as _, RenderOnce, SharedString,
    Styled as _, Window, div, px,
};

use super::{
    SLOW, floating,
    frame::{CancelHandler, framed, heading},
    shown::shown,
};
use crate::theme;

/// The size in a window that has room for it; a smaller window makes it smaller.
const WIDTH: f32 = 900.;
const HEIGHT: f32 = 640.;

/// A card of fixed size with a title and a cross. Its content fills the rest up to the edges
/// and scrolls by itself. The keyboard starts on the card as a whole, Tab does not leave it,
/// and Escape and the cross close it.
#[derive(IntoElement)]
pub struct Modal {
    title: SharedString,
    focus: FocusHandle,
    content: Vec<AnyElement>,
    on_close: CancelHandler,
}

impl Modal {
    /// Escape and Tab need the keyboard to be inside: the caller focuses `focus` when it opens
    /// the modal.
    pub fn new(
        title: impl Into<SharedString>,
        focus: &FocusHandle,
        on_close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            title: shown(title.into()),
            focus: focus.clone(),
            content: Vec::new(),
            on_close: Rc::new(on_close),
        }
    }

    /// Adds to what stands below the title, side by side.
    #[must_use]
    pub fn child(mut self, content: impl IntoElement) -> Self {
        self.content.push(content.into_any_element());
        self
    }
}

impl RenderOnce for Modal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let line = theme::current(cx).colors.line;
        let ids = ("modal-title", "modal-close");
        let head = heading(ids, self.title.clone(), Rc::clone(&self.on_close))
            .border_b_1()
            .border_color(line);
        let content = div().flex_1().min_h_0().flex().children(self.content);
        let card = floating(cx)
            .w(px(WIDTH))
            .h(px(HEIGHT))
            .max_w_full()
            .max_h_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(head)
            .child(content);
        framed(
            card,
            self.title,
            &self.focus,
            self.on_close,
            SLOW,
            window,
            cx,
        )
    }
}
