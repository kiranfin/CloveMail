//! Dialogs that just closed stay a moment to fade out. They take no input anymore.

use gpui_kit::{
    AnyElement, AnyView, Context, FocusHandle, IntoElement as _, ParentElement as _, Styled as _,
    Window, div,
};

use super::Shell;
use crate::components::{Inert, QUICK, arrived};

#[derive(Default)]
pub(super) struct Leaving {
    /// What was drawn last.
    shown: Vec<(AnyView, FocusHandle)>,
    /// Those on their way out, each with a number of its own.
    gone: Vec<(usize, AnyView)>,
    count: usize,
}

impl Leaving {
    /// Takes in what is open now. Returns the keyboards of what is not among it anymore.
    fn follow(&mut self, open: Vec<(AnyView, FocusHandle)>) -> Vec<FocusHandle> {
        let is_open = |view: &AnyView| {
            open.iter()
                .any(|(one, _)| one.entity_id() == view.entity_id())
        };
        self.gone.retain(|(_, view)| !is_open(view));
        let mut closed = Vec::new();
        for (view, keys) in &self.shown {
            if !is_open(view) {
                self.count += 1;
                self.gone.push((self.count, view.clone()));
                closed.push(keys.clone());
            }
        }
        self.shown = open;
        closed
    }
}

impl Shell {
    /// The open dialogs above the window, and above them those that fade out.
    pub(super) fn dialogs(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let open = self.open_dialogs(cx);
        let mut drawn: Vec<_> = open
            .iter()
            .map(|(view, _)| view.clone().into_any_element())
            .collect();
        for keys in self.leaving.follow(open) {
            // The keyboard must not stay in what is gone.
            if keys.contains_focused(window, cx) {
                cx.defer_in(window, Self::keep_keys);
            }
        }
        let mut faded = Vec::new();
        for (number, view) in &self.leaving.gone {
            let gone = arrived(("dialog-out", *number), QUICK, window, cx);
            if gone < 1. {
                let layer = div().absolute().inset_0().opacity(1. - gone);
                drawn.push(layer.child(Inert::new(view.clone())).into_any_element());
            } else {
                faded.push(*number);
            }
        }
        self.leaving
            .gone
            .retain(|(number, _)| !faded.contains(number));
        drawn
    }
}
