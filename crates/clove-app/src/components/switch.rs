//! A switch that is on or off.

use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _, Window, base::Button,
    base::motion::transition, div, px,
};

use super::{NORMAL, curve, icon::hint};
use crate::theme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// How far the knob goes from off to on.
const TRAVEL: f32 = 14.;

/// An on and off switch. `label` is its tooltip and its name for screen readers.
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    label: SharedString,
    on: bool,
    on_click: ClickHandler,
}

impl Switch {
    /// `on_click` should flip the value behind `on`.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        on: bool,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            on,
            on_click: Box::new(on_click),
        }
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let (track, knob) = if self.on {
            (c.primary, c.primary_ink)
        } else {
            (c.control, c.muted)
        };
        let at = if self.on { TRAVEL } else { 0. };
        let at = transition((self.id.clone(), "knob"), px(at), curve(NORMAL), window, cx);
        let knob = div().size(px(14.)).ml(at).rounded(px(7.)).bg(knob);
        let place = div().w_full().flex().px(px(2.));
        let accent = c.accent;
        Button::new(self.id)
            .accessibility_label(self.label.clone())
            .selected(self.on)
            .aria_toggled(if self.on {
                gpui_kit::Toggled::True
            } else {
                gpui_kit::Toggled::False
            })
            .w(px(34.))
            .h(px(20.))
            .flex_shrink_0()
            .rounded(px(10.))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(accent))
            .bg(track)
            .tooltip(hint(self.label))
            .on_click(self.on_click)
            .child(place.child(knob))
    }
}
