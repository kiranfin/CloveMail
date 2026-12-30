//! The dialogs that lie above the window.

use gpui_kit::{AnyElement, AnyView, IntoElement as _};

use super::Shell;

impl Shell {
    /// The dialogs that are open, above the window.
    pub(super) fn dialogs(&self) -> impl Iterator<Item = AnyElement> {
        let element = |view: AnyView| view.into_any_element();
        let account = self.dialog.as_ref().map(|(view, _)| view.clone().into());
        let picker = self.picker.as_ref().map(|(view, _)| view.clone().into());
        let editor = self
            .rules
            .editor
            .as_ref()
            .map(|(view, _)| view.clone().into());
        let copy = self
            .rules
            .copy
            .as_ref()
            .map(|(view, _)| view.clone().into());
        let folder = self
            .folder_dialog
            .as_ref()
            .map(|(view, _)| view.clone().into());
        let spam = self
            .spam_dialog
            .as_ref()
            .map(|(view, _)| view.clone().into());
        let day = self
            .day_dialog
            .as_ref()
            .map(|(view, _)| view.clone().into());
        [account, picker, editor, copy, folder, spam, day]
            .into_iter()
            .flatten()
            .map(element)
    }
}
