//! A question or a task that has to be finished before anything else.

use std::{rc::Rc, sync::Arc};

use gpui_kit::{
    AnyElement, App, ElementId, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, SharedString, Styled as _, Window,
    base::TestSupportExt as _, div, px,
};

use super::Scrolled;
use super::{
    ActionButton, NORMAL, floating,
    frame::{CancelHandler, framed, heading},
    shown::shown,
};

/// Wide enough for a short question.
const WIDTH: f32 = 430.;

/// What a dialog keeps while it is on screen.
struct Parts {
    /// Around the body, to tell a field in it from a button below.
    body: FocusHandle,
    /// The last button, which is the one that does no harm.
    safe: FocusHandle,
    /// The title of the dialog that has had its keyboard moved to where it starts.
    started: Option<SharedString>,
}

/// A card over the dimmed window. Title and buttons stay in place while the body scrolls.
/// The keyboard starts in the first field, or on the last button if there is none, Tab does
/// not leave it, and Escape and the cross cancel.
#[derive(IntoElement)]
pub struct Dialog {
    title: SharedString,
    focus: FocusHandle,
    width: Pixels,
    body: Vec<AnyElement>,
    buttons: Vec<ActionButton>,
    on_cancel: CancelHandler,
}

impl Dialog {
    /// Escape and Tab need the keyboard to be inside: the caller focuses `focus` when it opens
    /// the dialog. Every dialog on screen needs a handle of its own.
    pub fn new(
        title: impl Into<SharedString>,
        focus: &FocusHandle,
        on_cancel: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            title: shown(title.into()),
            focus: focus.clone(),
            width: px(WIDTH),
            body: Vec::new(),
            buttons: Vec::new(),
            on_cancel: Rc::new(on_cancel),
        }
    }

    /// For content that needs more room than a question.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = px(width);
        self
    }

    /// Adds a block below the ones before.
    #[must_use]
    pub fn child(mut self, block: impl IntoElement) -> Self {
        self.body.push(block.into_any_element());
        self
    }

    /// The buttons at the bottom right: the main one first, and the one that does no harm
    /// last.
    #[must_use]
    pub fn buttons(mut self, buttons: impl IntoIterator<Item = ActionButton>) -> Self {
        self.buttons.extend(buttons);
        self
    }
}

/// The caller gives the keyboard to the dialog as a whole; from there it goes on to where
/// the dialog starts. Only once, so that a click beside the fields does not move it again.
fn start(
    parts: &Entity<Parts>,
    dialog: &FocusHandle,
    title: &SharedString,
    window: &mut Window,
    cx: &mut App,
) {
    if !dialog.is_focused(window) || parts.read(cx).started.as_ref() == Some(title) {
        return;
    }
    let (parts, dialog, title) = (parts.clone(), dialog.clone(), title.clone());
    // After this frame, which knows what Tab can stop at.
    window.defer(cx, move |window, cx| {
        if !dialog.is_focused(window) {
            return;
        }
        window.focus_next(cx);
        let (body, safe) = parts.update(cx, |parts, _| {
            parts.started = Some(title);
            (parts.body.clone(), parts.safe.clone())
        });
        if !body.contains_focused(window, cx) {
            safe.focus(window, cx);
        }
    });
}

impl Dialog {
    /// Moves the keyboard to where the dialog starts. Returns what holds its body.
    fn keyboard(&mut self, window: &mut Window, cx: &mut App) -> FocusHandle {
        let key = ElementId::NamedChild(Arc::new(ElementId::from(&self.focus)), "parts".into());
        let parts = window.use_keyed_state(key, cx, |_, cx| Parts {
            body: cx.focus_handle(),
            safe: cx.focus_handle().tab_stop(true),
            started: None,
        });
        start(&parts, &self.focus, &self.title, window, cx);
        if let Some(last) = self.buttons.pop() {
            self.buttons.push(last.track_focus(&parts.read(cx).safe));
        }
        parts.read(cx).body.clone()
    }
}

impl RenderOnce for Dialog {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let held = self.keyboard(window, cx);
        let column = div()
            .track_focus(&held)
            .px(px(20.))
            .pt(px(4.))
            // Without buttons the body has the card's own padding below it.
            .pb(px(if self.buttons.is_empty() { 20. } else { 10. }))
            .flex()
            .flex_col()
            .gap(px(12.))
            .children(self.body);
        let body = Scrolled::column("dialog-body", column).min_h_0();
        let footer = (!self.buttons.is_empty()).then(|| {
            div()
                .id("dialog-footer")
                .test_support()
                .flex_shrink_0()
                .flex()
                .justify_end()
                .gap(px(8.))
                .px(px(20.))
                .pt(px(12.))
                .pb(px(18.))
                .children(self.buttons)
        });
        let ids = ("dialog-title", "dialog-close");
        let card = floating(cx)
            .w(self.width)
            .max_h_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(heading(ids, self.title.clone(), Rc::clone(&self.on_cancel)))
            .child(body)
            .children(footer);
        framed(
            card,
            self.title,
            &self.focus,
            self.on_cancel,
            NORMAL,
            window,
            cx,
        )
    }
}
