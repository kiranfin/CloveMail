//! Reading and changing the settings, and what follows from a change.

use clove_core::{
    Appearance, Glance, LanguageChoice, Motion, Settings, Store, TextSize, UndoWindow,
    mail::AccountId, notify::Notifications,
};
use gpui_kit::{Context, Window};

use super::{Shell, ToggleSidebar};
use crate::{
    autoloading,
    data::SETTINGS,
    glancing,
    strings::{self, Spoken, Text},
    text_size, theme, window_place,
};

/// The saved settings. A file that cannot be read stays as it is, and the user is told.
pub(super) fn read(store: &Store) -> (Settings, Option<Text>) {
    match store.load(SETTINGS) {
        Ok(settings) => (settings, None),
        Err(error) => {
            tracing::warn!(%error, "the settings cannot be read");
            (Settings::default(), Some(strings::SETTINGS_UNREADABLE))
        }
    }
}

/// Saves where the window is when it closes, for the next start.
pub(super) fn remember_window_on_close(window: &mut Window, cx: &mut Context<Shell>) {
    let view = cx.entity().downgrade();
    window.on_window_should_close(cx, move |window, cx| {
        // The shell is gone when the window closes; then nothing is left to save.
        view.update(cx, |this, cx| {
            let may = this.may_quit(window, cx);
            if may {
                this.remember_window(window, cx);
            }
            may
        })
        .unwrap_or(true)
    });
}

impl Shell {
    /// Writes `change` into the settings and lets the whole app follow.
    pub(super) fn change_settings(
        &mut self,
        change: impl Fn(&mut Settings),
        cx: &mut Context<Self>,
    ) {
        match self.store.update(SETTINGS, &change) {
            Ok(settings) => {
                self.settings = settings;
                self.trouble = None;
            }
            Err(error) => {
                tracing::warn!(%error, "the settings cannot be saved");
                // For this run the choice holds anyway.
                change(&mut self.settings);
                self.trouble = Some(strings::SETTINGS_NOT_SAVED);
            }
        }
        self.follow_settings(cx);
    }

    /// Applies the language, the look and the motion of the settings.
    pub(super) fn follow_settings(&mut self, cx: &mut Context<Self>) {
        strings::speak(self.settings.language.language(self.system));
        cx.set_global(Spoken);
        glancing::set(self.settings.glance, cx);
        autoloading::set(self.settings.load_pictures, cx);
        text_size::set(self.settings.mail_text, cx);
        theme::apply(self.settings.appearance, cx);
        cx.set_reduce_motion(self.settings.motion.reduces(self.asked.comfort.animations));
        self.inform_settings(cx);
        let chosen = self.settings.notifications.clone();
        self.notifier
            .update(cx, |notifier, _| notifier.choose(chosen));
        cx.notify();
    }

    pub(super) fn toggle_sidebar(
        &mut self,
        _: &ToggleSidebar,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.change_settings(|settings| settings.sidebar_narrow ^= true, cx);
    }

    pub(super) fn set_appearance(&mut self, appearance: Appearance, cx: &mut Context<Self>) {
        self.change_settings(move |settings| settings.appearance = appearance, cx);
    }

    pub(super) fn set_own_mood(&mut self, look: Appearance, cx: &mut Context<Self>) {
        self.change_settings(move |settings| settings.own_mood = Some(look), cx);
    }

    pub(super) fn set_language(&mut self, language: LanguageChoice, cx: &mut Context<Self>) {
        self.change_settings(move |settings| settings.language = language, cx);
    }

    pub(super) fn set_undo(&mut self, undo: UndoWindow, cx: &mut Context<Self>) {
        self.change_settings(move |settings| settings.undo = undo, cx);
    }

    pub(super) fn set_notifications(&mut self, chosen: Notifications, cx: &mut Context<Self>) {
        self.change_settings(move |settings| settings.notifications = chosen.clone(), cx);
    }

    pub(super) fn set_last_sender(&mut self, account: AccountId, cx: &mut Context<Self>) {
        self.change_settings(move |settings| settings.last_sender = Some(account.0), cx);
    }

    pub(super) fn toggle_motion(&mut self, cx: &mut Context<Self>) {
        // The switch shows what holds now, so it turns that around.
        let chosen = if cx.reduce_motion() {
            Motion::Moving
        } else {
            Motion::Reduced
        };
        self.change_settings(move |settings| settings.motion = chosen, cx);
    }

    pub(super) fn decline_contrast(&mut self, cx: &mut Context<Self>) {
        self.change_settings(|settings| settings.contrast_declined = true, cx);
    }

    pub(super) fn set_mail_text(
        &mut self,
        change: fn(TextSize) -> TextSize,
        cx: &mut Context<Self>,
    ) {
        self.change_settings(
            move |settings| settings.mail_text = change(settings.mail_text),
            cx,
        );
        // Mails that are on screen already are drawn anew.
        cx.refresh_windows();
    }

    pub(super) fn toggle_glance(&mut self, cx: &mut Context<Self>) {
        self.change_settings(
            |settings| {
                settings.glance = match settings.glance {
                    Glance::Shown => Glance::Hidden,
                    Glance::Hidden => Glance::Shown,
                };
            },
            cx,
        );
    }

    pub(super) fn toggle_pictures(&mut self, cx: &mut Context<Self>) {
        self.change_settings(|settings| settings.load_pictures ^= true, cx);
    }

    pub(super) fn remember_window(&mut self, window: &Window, cx: &mut Context<Self>) {
        let place = window_place::of(window, cx);
        self.change_settings(move |settings| settings.window = Some(place), cx);
    }
}
