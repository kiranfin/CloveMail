//! The text button of dialogs, forms and messages.

use gpui_kit::{
    App, ClickEvent, ElementId, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Rgba, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, base::Button, base::TestSupportExt as _, prelude::FluentBuilder as _, px,
};

use super::{cut_line, icon, icon::hint};
use crate::theme::{self, Palette};

/// How much a button draws the eye.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    /// The main action of a screen.
    Primary,
    /// Everything else.
    Secondary,
    /// Leads to something destructive, but asks first.
    SecondaryDanger,
    /// The main action, when it destroys something.
    Danger,
}

impl ButtonKind {
    /// The background and the letters.
    fn colors(self, c: &Palette) -> (Rgba, Rgba) {
        match self {
            Self::Primary => (c.primary, c.primary_ink),
            Self::Secondary => (c.control, c.text),
            Self::SecondaryDanger => (c.control, c.bad),
            Self::Danger => (c.danger, c.danger_ink),
        }
    }
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A labelled button.
#[derive(IntoElement)]
pub struct ActionButton {
    id: ElementId,
    label: SharedString,
    kind: ButtonKind,
    icon: Option<&'static str>,
    small: bool,
    enabled: bool,
    shrinking: bool,
    tooltip: Option<SharedString>,
    /// The keyboard can be put on it from outside.
    focus: Option<FocusHandle>,
    on_click: Option<ClickHandler>,
}

impl ActionButton {
    /// A button that does nothing until [`Self::on_click`] is set.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, kind: ButtonKind) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind,
            icon: None,
            small: false,
            enabled: true,
            shrinking: false,
            tooltip: None,
            focus: None,
            on_click: None,
        }
    }

    /// What it says.
    pub(super) fn label(&self) -> SharedString {
        self.label.clone()
    }

    /// For an action whose sign says something that its words should not have to.
    #[must_use]
    pub fn icon(mut self, name: &'static str) -> Self {
        self.icon = Some(name);
        self
    }

    /// For lines that are too low for the usual size.
    #[must_use]
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    /// For a label of any length, such as a path: it is cut off where the room ends.
    #[must_use]
    pub fn shrinking(mut self) -> Self {
        self.shrinking = true;
        self
    }

    /// Says more than the label has room for.
    #[must_use]
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// A disabled button is dimmed and ignores clicks.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// So that the keyboard can be put on it.
    #[must_use]
    pub(crate) fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Called on click, Enter or Space.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

/// The height and room of the usual button, or of the small one.
fn sized(button: Button, small: bool, radius: f32) -> Button {
    let button = button.rounded(px(radius));
    if small {
        button.h(px(24.)).px(px(9.))
    } else {
        button.h(px(30.)).min_w(px(88.)).px(px(13.))
    }
}

impl RenderOnce for ActionButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let (c, radius) = (theme.colors.clone(), theme.radii.control);
        let (background, text) = self.kind.colors(&c);
        let solid = matches!(self.kind, ButtonKind::Primary | ButtonKind::Danger);
        // The accent would not be seen on a button of that color.
        let ring = if solid { text } else { c.accent };
        let button = Button::new(self.id);
        let button = match &self.focus {
            Some(focus) => button.track_focus(focus),
            None => button,
        };
        button
            .accessibility_label(self.label.clone())
            .map(|this| sized(this, self.small, radius))
            .map(|this| {
                if self.shrinking {
                    this.min_w_0().overflow_hidden()
                } else {
                    this.flex_shrink_0()
                }
            })
            .border_2()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(ring))
            .disabled(!self.enabled)
            .when(!self.enabled, |this| this.opacity(0.45))
            .bg(background)
            .text_color(text)
            .font_weight(if solid {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            })
            .hover(move |style| {
                if solid {
                    style.opacity(0.9)
                } else {
                    style.bg(c.control_hover)
                }
            })
            .active(|style| style.opacity(0.8))
            .when_some(self.on_click, Button::on_click)
            .when_some(self.tooltip, |this, text| this.tooltip(hint(text)))
            .gap(px(6.))
            .when_some(self.icon, |this, name| {
                this.child(icon(name, text).size(px(14.)))
            })
            .map(|this| {
                if self.shrinking {
                    let label = cut_line().id("cut-line").test_support();
                    this.child(label.child(self.label))
                } else {
                    this.child(self.label)
                }
            })
    }
}
