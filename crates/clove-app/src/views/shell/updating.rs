//! Joins the updating to the window: when its dialog may open, what of it is saved in the
//! settings, and how the app closes for Setup without losing anything.

use std::{
    mem::Discriminant,
    path::{Path, PathBuf},
};

use gpui_kit::{
    AnyView, App, AppContext as _, Context, Entity, FocusHandle, Focusable as _, Window,
};

use super::Shell;
use crate::{
    services::UpdateServices,
    updates::{Asked, Step, UpdateEvent, Updates},
    views::updates::UpdateDialog,
};

/// What the window keeps about newer versions.
pub(super) struct Updating {
    /// The search and the download.
    pub(super) model: Entity<Updates>,
    /// What is said about them.
    dialog: Entity<UpdateDialog>,
    pub(super) open: bool,
    /// The step the dialog last showed, so that the keyboard starts anew when it changes.
    shown: Option<Discriminant<Step>>,
    /// The installer that is started once the window has closed.
    setup: Option<PathBuf>,
}

impl Shell {
    pub(super) fn make_updating(
        services: UpdateServices,
        database: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Updating {
        // Beside the database: installers are large and do not travel with a roaming profile.
        let folder = database.with_file_name("updates");
        let model = cx.new(|cx| Updates::new(services, folder, cx));
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&model, window, |this, _, event, window, cx| match event {
            UpdateEvent::Skipped(version) => {
                this.change_settings(
                    |settings| settings.skipped_update = Some(version.clone()),
                    cx,
                );
            }
            UpdateEvent::Ready(setup) => {
                this.updating.setup = Some(setup.clone());
                this.close_for_setup(window, cx);
            }
        })
        .detach();
        let dialog = cx.new(|cx| UpdateDialog::new(model.clone(), cx));
        Updating {
            model,
            dialog,
            open: false,
            shown: None,
            setup: None,
        }
    }

    /// Looks for a newer version, unless the settings say not to.
    pub(super) fn check_at_start(&mut self, cx: &mut Context<Self>) {
        if !self.settings.no_update_check {
            self.check(Asked::AtStart, cx);
        }
    }

    pub(super) fn check_now(&mut self, cx: &mut Context<Self>) {
        self.check(Asked::ByHand, cx);
    }

    fn check(&mut self, asked: Asked, cx: &mut Context<Self>) {
        let skipped = self.settings.skipped_update.clone();
        self.updating
            .model
            .update(cx, |updates, cx| updates.check(asked, skipped, cx));
    }

    pub(super) fn show_update(&mut self, cx: &mut Context<Self>) {
        self.updating.model.update(cx, Updates::show);
    }

    pub(super) fn toggle_check_at_start(&mut self, cx: &mut Context<Self>) {
        self.change_settings(|settings| settings.no_update_check ^= true, cx);
    }

    /// Opens or closes the dialog to fit what there is to say. It waits while anything else
    /// is open, and then stays until it is put away.
    pub(super) fn follow_updates(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let updates = self.updating.model.read(cx);
        let (wanted, kind) = (updates.wants_dialog(), updates.step_kind());
        let free = self.updating.open
            || !(self.asked()
                || self.covered()
                || self.address_menu.is_some()
                || self.opened.which().is_some());
        if !(wanted && free) {
            self.updating.open = false;
            self.updating.shown = None;
        } else if self.updating.shown != Some(kind) {
            self.updating.open = true;
            self.updating.shown = Some(kind);
            self.updating
                .dialog
                .update(cx, |dialog, cx| dialog.start(window, cx));
        }
    }

    /// The dialog and its keyboard, while it is open.
    pub(super) fn update_dialog(&self, cx: &App) -> Option<(AnyView, FocusHandle)> {
        let dialog = &self.updating.dialog;
        let open = self.updating.open;
        open.then(|| (dialog.clone().into(), dialog.read(cx).focus_handle(cx)))
    }

    /// Passes the installer on, now that the window is on its way out.
    pub(super) fn hand_over_setup(&mut self, cx: &mut Context<Self>) {
        if let Some(setup) = self.updating.setup.take() {
            self.updating.model.read(cx).hand_over(setup);
        }
    }

    /// The user would rather keep what is under way than update now.
    pub(super) fn give_up_setup(&mut self, cx: &mut Context<Self>) {
        if self.updating.setup.take().is_some() {
            self.updating.model.update(cx, Updates::drop_ready);
        }
    }
}
