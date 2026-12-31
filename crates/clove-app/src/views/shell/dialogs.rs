//! The dialogs that lie above the window.

use gpui_kit::{AnyView, App, Entity, FocusHandle, Focusable};

use super::Shell;

fn open<V: Focusable + gpui_kit::Render, S>(
    dialog: Option<&(Entity<V>, S)>,
    cx: &App,
) -> Option<(AnyView, FocusHandle)> {
    dialog.map(|(view, _)| (view.clone().into(), view.read(cx).focus_handle(cx)))
}

impl Shell {
    /// The dialogs that are open, in the order they are drawn in, each with its keyboard.
    pub(super) fn open_dialogs(&self, cx: &App) -> Vec<(AnyView, FocusHandle)> {
        let settings = self.options.view.as_ref().filter(|_| self.options.open);
        // The modals first: everything else opens above them.
        [
            open(settings, cx),
            open(self.rules.page.as_ref(), cx),
            open(self.dialog.as_ref(), cx),
            open(self.picker.as_ref(), cx),
            open(self.rules.editor.as_ref(), cx),
            open(self.rules.copy.as_ref(), cx),
            open(self.folder_dialog.as_ref(), cx),
            open(self.day_dialog.as_ref(), cx),
            open(self.overview.as_ref(), cx),
            self.update_dialog(cx),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}
