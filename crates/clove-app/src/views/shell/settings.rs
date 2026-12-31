//! Opening the settings, keeping it up to date and doing what it asks for.

use gpui_kit::{AppContext as _, Context, Entity, Subscription, Window};

use super::{Shell, ShowSettings};
use crate::views::settings::{Section, SettingsAsk, SettingsPage};

/// The modal of settings.
#[derive(Default)]
pub(super) struct Options {
    /// Kept after closing, so that they open where they were left.
    pub(super) view: Option<(Entity<SettingsPage>, Subscription)>,
    pub(super) open: bool,
}

impl Shell {
    pub(super) fn show_settings_by_key(
        &mut self,
        _: &ShowSettings,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.asked() {
            self.open_settings(None, window, cx);
        }
    }

    /// Shows the settings: at `section`, else where it was left.
    pub(super) fn open_settings(
        &mut self,
        section: Option<Section>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The rules lie above the settings.
        self.close_rules();
        let page = match &self.options.view {
            Some((page, _)) => page.clone(),
            None => self.make_settings(window, cx),
        };
        page.update(cx, |page, cx| {
            let section = section.unwrap_or_else(|| page.section());
            page.show(section, cx);
            page.take_keys(window, cx);
        });
        self.options.open = true;
        cx.notify();
    }

    fn make_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<SettingsPage> {
        let database = self.database.clone();
        let settings = self.settings.clone();
        let updates = self.updating.model.clone();
        let page = cx.new(|cx| SettingsPage::new(database, settings, &self.book, updates, cx));
        let asked = cx.subscribe_in(&page, window, |this, _, ask, window, cx| {
            this.on_settings(ask, window, cx);
        });
        self.options.view = Some((page.clone(), asked));
        page
    }

    fn on_settings(&mut self, ask: &SettingsAsk, window: &mut Window, cx: &mut Context<Self>) {
        match *ask {
            SettingsAsk::AddAddress => self.open_address(None, window, cx),
            SettingsAsk::EditAddress(id) => self.open_address(Some(id), window, cx),
            SettingsAsk::Rules(id) => self.show_rules(id, window, cx),
            SettingsAsk::Undo(undo) => self.set_undo(undo, cx),
            SettingsAsk::Language(language) => self.set_language(language, cx),
            SettingsAsk::Motion => self.toggle_motion(cx),
            SettingsAsk::Glance => self.toggle_glance(cx),
            SettingsAsk::Notify(ref chosen) => self.set_notifications(chosen.clone(), cx),
            SettingsAsk::SpamChanged => self.inform_inbox(cx),
            SettingsAsk::EmptyTrash(id) => self.empty_trash(id, window, cx),
            SettingsAsk::CheckAtStart => self.toggle_check_at_start(cx),
            SettingsAsk::CheckNow => self.check_now(cx),
            SettingsAsk::ShowUpdate => {
                self.close_settings(window, cx);
                self.show_update(cx);
            }
            SettingsAsk::Close => self.close_settings(window, cx),
        }
    }

    fn close_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.options.open = false;
        self.give_back(window, cx);
        cx.notify();
    }

    /// Hands the page the settings and addresses as they are now.
    pub(super) fn inform_settings(&self, cx: &mut Context<Self>) {
        if let Some((page, _)) = &self.options.view {
            page.update(cx, |page, cx| page.follow(&self.settings, &self.book, cx));
        }
    }
}
