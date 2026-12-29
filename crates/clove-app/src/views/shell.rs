//! The main window: title bar, toolbar, side panel and start page.

mod menus;
mod preferences;

use clove_core::{Settings, Store, UiLanguage};
use gpui_kit::{
    Context, FocusHandle, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    Styled as _, Window, actions, div, px,
};

use super::{side_panel, start_page};
use crate::{
    components::{SmoothScroll, title_bar, toast},
    strings, theme,
};

actions!(
    clove,
    [
        /// Folds the side panel to its icons, or unfolds it.
        ToggleSidebar
    ]
);

use menus::Opened;

/// The main window.
pub struct Shell {
    store: Store,
    settings: Settings,
    /// What Windows speaks, for the choice that follows it.
    system: UiLanguage,
    /// Where the keyboard is while it is nowhere in particular, so that shortcuts work.
    focus: FocusHandle,
    opened: Opened,
    /// Something went wrong that the user has to know.
    trouble: Option<strings::Text>,
}

impl Shell {
    /// The window on the data folder of `store`, on a Windows that speaks `system`.
    pub fn new(
        store: Store,
        system: UiLanguage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        // What had the keyboard may be gone, such as a closed menu; shortcuts must go on.
        cx.on_focus_lost(window, |this, window, cx| this.focus.focus(window, cx))
            .detach();
        let (settings, trouble) = preferences::read(&store);
        let mut this = Self {
            store,
            settings,
            system,
            focus,
            opened: Opened::default(),
            trouble,
        };
        this.follow_settings(cx);
        preferences::remember_window_on_close(window, cx);
        this
    }

    /// The settings as they are now.
    #[must_use]
    pub fn settings(&self) -> &Settings {
        &self.settings
    }
}

impl Render for Shell {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let narrow = self.settings.sidebar_narrow;
        let bar = title_bar(self.menu_titles(cx), None, cx);
        let tools = self.toolbar(cx);
        let body = div()
            .flex_1()
            .min_h_0()
            .flex()
            .gap(px(8.))
            .px(px(8.))
            .pb(px(8.))
            .child(side_panel::side_panel(narrow, cx))
            .child(start_page::start_page(self.settings.appearance.scene, cx));
        let c = &theme::current(cx).colors;
        let typeface = theme::current(cx).appearance.typeface;
        let notice = self.trouble.map(|text| toast("trouble", text, None, cx));
        let content = div()
            .id("shell")
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::toggle_sidebar))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(c.bg)
            .text_color(c.text)
            .text_size(px(13.))
            .line_height(px(19.))
            .font_family(typeface.interface_family())
            .child(bar)
            .child(tools)
            .child(body)
            .children(notice);
        SmoothScroll::new(content)
    }
}
