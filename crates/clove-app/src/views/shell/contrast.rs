//! What Windows asks of the screen: less motion, which the app follows, and high contrast,
//! for which it offers its clearest scheme.

use std::sync::Arc;

use clove_core::{Appearance, ColorScheme};
use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, Window, div, px,
};

use super::Shell;
use crate::{
    comfort::Comfort,
    components::{ActionButton, ButtonKind, banner},
    strings,
};

/// What Windows said last, and how to ask it again.
pub(super) struct Asked {
    ask: Arc<dyn Fn() -> Comfort>,
    pub(super) comfort: Comfort,
}

impl Asked {
    /// Asks now, and again whenever the window comes to the front.
    pub(super) fn follow(
        ask: Arc<dyn Fn() -> Comfort>,
        window: &mut Window,
        cx: &mut Context<Shell>,
    ) -> Self {
        cx.observe_window_activation(window, Shell::reread_comfort)
            .detach();
        let comfort = ask();
        Self { ask, comfort }
    }
}

impl Shell {
    /// Asks Windows again when the window comes to the front, as it may have changed.
    pub(super) fn reread_comfort(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !window.is_window_active() {
            return;
        }
        let comfort = (self.asked.ask)();
        if comfort != self.asked.comfort {
            self.asked.comfort = comfort;
            self.follow_settings(cx);
        }
    }

    /// The offer of the scheme "Schwarz", until it is taken or declined.
    pub(super) fn contrast_offer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let taken = self.settings.appearance.scheme == ColorScheme::Schwarz;
        if !self.asked.comfort.high_contrast || taken || self.settings.contrast_declined {
            return None;
        }
        let appearance = Appearance {
            scheme: ColorScheme::Schwarz,
            ..self.settings.appearance
        };
        let take = cx.listener(move |this: &mut Self, _, _, cx| {
            this.set_appearance(appearance, cx);
        });
        let take = ActionButton::new("contrast-take", strings::USE_BLACK, ButtonKind::Secondary)
            .small()
            .on_click(take);
        let decline = cx.listener(|this: &mut Self, _, _, cx| this.decline_contrast(cx));
        let decline = ActionButton::new(
            "contrast-decline",
            strings::NO_THANKS,
            ButtonKind::Secondary,
        )
        .small()
        .on_click(decline);
        let buttons = div().flex().gap(px(8.)).child(take).child(decline);
        let said = strings::HIGH_CONTRAST;
        Some(banner(
            "contrast-offer",
            "info",
            said,
            Some(buttons.into_any_element()),
            cx,
        ))
    }
}
