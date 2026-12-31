//! A button of the toolbar.

use gpui_kit::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, RenderOnce, Rgba, SharedString, StatefulInteractiveElement, Styled as _,
    Window, base::Button, div, prelude::FluentBuilder as _, px,
};

use super::icon::{hint, icon};
use crate::theme;

/// The narrowest window in which the toolbar fits with its words.
const FULL_WIDTH: f32 = 1100.;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// How much a tool stands out.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Emphasis {
    Plain,
    /// The one main tool.
    Primary,
    /// Its panel or page is open.
    SwitchedOn,
}

/// An icon with a label. It keeps its place when it is disabled, and a click leaves the
/// keyboard where it was, so that shortcuts keep working on the list.
#[derive(IntoElement)]
pub struct ToolButton {
    id: ElementId,
    icon: &'static str,
    label: SharedString,
    emphasis: Emphasis,
    count: Option<usize>,
    /// The keys that do the same, for the tooltip.
    keys: Option<SharedString>,
    icon_only: bool,
    enabled: bool,
    /// What has to happen before a grey tool can be used, for its tooltip.
    why: Option<SharedString>,
    on_click: ClickHandler,
}

impl ToolButton {
    /// `icon` is the name of a bundled icon.
    pub fn new(
        id: impl Into<ElementId>,
        icon: &'static str,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            icon,
            label: label.into(),
            emphasis: Emphasis::Plain,
            count: None,
            keys: None,
            icon_only: false,
            enabled: true,
            why: None,
            on_click: Box::new(on_click),
        }
    }

    /// The one tool that stands out.
    #[must_use]
    pub fn primary(mut self) -> Self {
        self.emphasis = Emphasis::Primary;
        self
    }

    /// The number of things the tool applies to.
    #[must_use]
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    /// Names the keys that do the same in a tooltip.
    #[must_use]
    pub fn keys(mut self, keys: Option<SharedString>) -> Self {
        self.keys = keys;
        self
    }

    /// Moves the label into a tooltip, for narrow windows.
    #[must_use]
    pub fn icon_only(mut self, icon_only: bool) -> Self {
        self.icon_only = icon_only;
        self
    }

    /// Marks a tool whose panel or page is open.
    #[must_use]
    pub fn switched_on(mut self, switched_on: bool) -> Self {
        if switched_on {
            self.emphasis = Emphasis::SwitchedOn;
        }
        self
    }

    /// A disabled tool is grey and ignores clicks.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Says in the tooltip why a disabled tool cannot be used.
    #[must_use]
    pub fn why(mut self, why: Option<SharedString>) -> Self {
        self.why = why;
        self
    }

    /// The label with the keys, or with why it cannot be used. Nothing where the label says
    /// it all.
    fn tip(&self) -> Option<SharedString> {
        let label = &self.label;
        match (&self.why, &self.keys) {
            (Some(why), _) => Some(format!("{label}: {why}").into()),
            (None, Some(keys)) => Some(format!("{label} ({keys})").into()),
            (None, None) => self.icon_only.then(|| label.clone()),
        }
    }
}

/// The number at the end of the main tool.
fn badge(count: usize, ink: Rgba, radius: f32) -> impl IntoElement {
    div()
        .h(px(18.))
        .min_w(px(18.))
        .px(px(5.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius))
        .text_size(px(12.))
        .bg(Rgba { a: 0.2, ..ink })
        .child(count.to_string())
}

impl RenderOnce for ToolButton {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // A window below the size the layout is made for, as on a screen scaled far up, has
        // room for the signs only. The main tool keeps its word.
        let narrow = window.viewport_size().width < px(FULL_WIDTH);
        self.icon_only |= narrow && self.emphasis != Emphasis::Primary;
        let theme = theme::current(cx);
        let (c, radius) = (theme.colors.clone(), theme.radii.control);
        let solid = self.emphasis == Emphasis::Primary && self.enabled;
        let switched_on = self.emphasis == Emphasis::SwitchedOn;
        let ink = match (self.enabled, solid, switched_on) {
            (false, ..) => Rgba { a: 0.5, ..c.muted },
            (true, true, _) => c.primary_ink,
            (true, false, true) => c.accent,
            (true, false, false) => c.text,
        };
        // The accent would not be seen on the main tool, which has that color itself.
        let ring = if solid { c.primary_ink } else { c.accent };
        let count = self.count;
        let tip = self.tip();
        Button::new(self.id)
            .accessibility_label(self.label.clone())
            // Tab comes to it, but a click leaves the keyboard where it is.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .disabled(!self.enabled)
            .selected(switched_on)
            .h(px(30.))
            .px(px(if self.icon_only { 6. } else { 9. }))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(ring))
            .when(count.is_some(), |this| this.pr(px(6.)))
            .gap(px(7.))
            .flex_shrink_0()
            .rounded(px(theme::current(cx).radii.control))
            .text_color(ink)
            .font_weight(if solid {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            })
            .when(solid, |this| this.bg(c.primary))
            .when(switched_on, |this| this.bg(c.switched_on()))
            .hover(move |style| match (solid, switched_on) {
                (true, _) => style.opacity(0.9),
                (false, true) => style,
                (false, false) => style.bg(c.control),
            })
            .active(|style| style.opacity(0.8))
            .when_some(tip, |this, tip| this.tooltip(hint(tip)))
            .when_some(self.why, StatefulInteractiveElement::aria_description)
            .on_click(self.on_click)
            .child(icon(self.icon, ink))
            .when(!self.icon_only, |this| this.child(self.label))
            .children(count.map(|count| badge(count, ink, radius)))
    }
}

/// A short line between groups of tools.
pub fn tool_separator(cx: &App) -> impl IntoElement + use<> {
    div()
        .w(px(1.))
        .h(px(16.))
        .mx(px(6.))
        .flex_shrink_0()
        .bg(theme::current(cx).colors.line_strong)
        .opacity(0.6)
}
