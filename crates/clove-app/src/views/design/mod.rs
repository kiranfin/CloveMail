//! The page that changes the look. Every choice applies at once; the window saves it.

mod draw;

use clove_core::{Accent, AccentColor, Appearance};
use gpui_kit::{AppContext as _, Context, Entity, EventEmitter, Subscription, Window};

use crate::{
    components::{ColorPicked, ColorWheel, accent_on_screen},
    theme,
};

/// What the page asks the window for.
pub(crate) enum DesignAsk {
    /// Show and save this look.
    Look(Appearance),
    /// Keep this look as the own mood.
    SaveOwn(Appearance),
}

/// The page, as long as it was opened once.
pub(crate) struct DesignPage {
    /// The look when the page was opened, to go back to.
    before: Appearance,
    own: Option<Appearance>,
    /// The color wheel, while it is unfolded.
    wheel: Option<(Entity<ColorWheel>, Subscription)>,
}

impl EventEmitter<DesignAsk> for DesignPage {}

impl DesignPage {
    pub(crate) fn new(before: Appearance, own: Option<Appearance>) -> Self {
        Self {
            before,
            own,
            wheel: None,
        }
    }

    /// Takes over the own mood as it is saved now.
    pub(crate) fn set_own(&mut self, own: Option<Appearance>, cx: &mut Context<Self>) {
        self.own = own;
        cx.notify();
    }

    /// Asks for another look. The wheel would show a color that no longer holds, so it folds.
    fn pick(&mut self, look: Appearance, cx: &mut Context<Self>) {
        self.wheel = None;
        cx.emit(DesignAsk::Look(look));
        cx.notify();
    }

    fn toggle_wheel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.wheel.take().is_none() {
            let color = accent_on_screen(cx);
            let wheel = cx.new(|cx| ColorWheel::new(color, window, cx));
            let picked = cx.subscribe(&wheel, |_, _, picked: &ColorPicked, cx| {
                Self::pick_own_color(picked.0, cx);
            });
            self.wheel = Some((wheel, picked));
        }
        cx.notify();
    }

    fn pick_own_color(color: AccentColor, cx: &mut Context<Self>) {
        let look = Appearance {
            accent: Accent::Custom(color),
            ..theme::current(cx).appearance
        };
        cx.emit(DesignAsk::Look(look));
    }
}
