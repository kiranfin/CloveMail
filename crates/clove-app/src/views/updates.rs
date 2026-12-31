//! The dialog about a newer version: what is new, how far the download is and what went
//! wrong. The window only lets it open when nothing else is in the way.

use clove_core::release::{Release, release_notes as notes_of};
use gpui_kit::{
    AnyElement, App, Context, Entity, FocusHandle, Focusable, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Window, base::TestSupportExt as _, div,
};

use crate::{
    components::{ActionButton, ButtonKind, Dialog, Link, progress_bar, release_notes, said},
    strings, theme,
    updates::{LoadProblem, Step, Updates, VERSION},
};

const WIDTH: f32 = 520.;

/// The update dialog of the window.
pub(crate) struct UpdateDialog {
    updates: Entity<Updates>,
    focus: FocusHandle,
}

impl UpdateDialog {
    pub(crate) fn new(updates: Entity<Updates>, cx: &mut Context<Self>) -> Self {
        cx.observe(&updates, |_, _, cx| cx.notify()).detach();
        Self {
            updates,
            focus: cx.focus_handle(),
        }
    }

    /// Puts the keyboard where the dialog of the step on screen starts.
    pub(crate) fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A new handle, so that the dialog starts anew on its safe button.
        self.focus = cx.focus_handle();
        let focus = self.focus.clone();
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        cx.notify();
    }

    fn button(
        id: &'static str,
        label: strings::Text,
        kind: ButtonKind,
        act: fn(&mut Updates, &mut Context<Updates>),
        cx: &mut Context<Self>,
    ) -> ActionButton {
        ActionButton::new(id, label, kind)
            .on_click(cx.listener(move |this, _, _, cx| this.updates.update(cx, act)))
    }

    /// The frame of every step, which Escape puts away by `cancel`.
    fn frame(
        &self,
        title: strings::Text,
        cancel: fn(&mut Updates, &mut Context<Updates>),
    ) -> Dialog {
        let updates = self.updates.clone();
        Dialog::new(title, &self.focus, move |_, cx| {
            updates.update(cx, cancel);
        })
        .width(WIDTH)
    }

    fn dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let updates = self.updates.read(cx);
        let installed = updates.installed();
        match updates.step() {
            Step::Found(release) => {
                let release = release.clone();
                Some(self.found(&release, installed, cx))
            }
            Step::Loading(_, progress) => {
                let percent = progress.percent();
                Some(self.loading(percent, cx))
            }
            Step::LoadFailed(release, problem) => {
                let (page, problem) = (release.page(), *problem);
                Some(self.load_failed(page, problem, cx))
            }
            // The dialog fades with nothing new to say.
            _ => None,
        }
    }

    fn found(&self, release: &Release, installed: bool, cx: &mut Context<Self>) -> AnyElement {
        let version = release.version.to_string();
        let (label, after) = if installed {
            (strings::UPDATE_NOW, strings::RESTART_NOTE)
        } else {
            (strings::RELEASE_PAGE, strings::PORTABLE_NOTE)
        };
        let primary = ButtonKind::Primary;
        let update = Self::button("update-now", label, primary, Updates::install, cx);
        let quiet = ButtonKind::Secondary;
        let skip = Self::button(
            "update-skip",
            strings::SKIP_VERSION,
            quiet,
            Updates::skip,
            cx,
        );
        let later = Self::button(
            "update-later",
            strings::UPDATE_LATER,
            quiet,
            Updates::dismiss,
            cx,
        );
        let notes = release_notes(&notes_of(&release.notes), cx);
        let muted = theme::current(cx).colors.muted;
        self.frame(strings::UPDATE_TITLE, Updates::dismiss)
            .child(said(strings::newer_version(&version, VERSION)))
            .child(notes)
            .child(said(after.get()).text_color(muted))
            .buttons([update, skip, later])
            .into_any_element()
    }

    fn loading(&self, percent: Option<u64>, cx: &mut Context<Self>) -> AnyElement {
        let cancel = Self::button(
            "update-cancel",
            strings::CANCEL,
            ButtonKind::Secondary,
            Updates::cancel,
            cx,
        );
        let text: SharedString = match percent {
            None => strings::UPDATE_LOADING.into(),
            Some(100) => strings::VERIFYING.into(),
            Some(percent) => strings::update_loading(percent).into(),
        };
        let share = percent.and_then(|percent| u8::try_from(percent).ok());
        let share = share.map_or(0., f32::from);
        let bar = div()
            .id("update-progress")
            .child(progress_bar(share / 100., cx))
            .test_support();
        self.frame(strings::UPDATING_TITLE, Updates::cancel)
            .child(said(text))
            .child(bar)
            .buttons([cancel])
            .into_any_element()
    }

    fn load_failed(
        &self,
        page: String,
        problem: LoadProblem,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let again = Self::button(
            "update-retry",
            strings::TRY_AGAIN,
            ButtonKind::Primary,
            Updates::install,
            cx,
        );
        let close = Self::button(
            "update-close",
            strings::CLOSE,
            ButtonKind::Secondary,
            Updates::dismiss,
            cx,
        );
        self.frame(strings::UPDATE_FAILED_TITLE, Updates::dismiss)
            .child(said(problem.text().get()))
            .child(page_link(page))
            .buttons([again, close])
            .into_any_element()
    }
}

/// A link to the page of the release, for when the app cannot do it itself.
fn page_link(page: String) -> impl IntoElement {
    let link = Link::new("update-page", strings::RELEASE_PAGE, move |_, _, cx| {
        cx.open_url(&page);
    });
    div().flex().flex_shrink_0().child(link)
}

impl Focusable for UpdateDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for UpdateDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().absolute().inset_0().children(self.dialog(cx))
    }
}
