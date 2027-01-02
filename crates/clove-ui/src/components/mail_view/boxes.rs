//! Boxes with their fill, lines and width, and the buttons of a mail.

use clove_core::{
    AccentColor,
    mail_html::{Align, Button, Cell, Frame, Width},
};
use gpui_kit::{
    Div, InteractiveElement as _, IntoElement as _, ParentElement as _, Rgba, SharedString,
    StatefulInteractiveElement as _, Styled as _, base::Button as BaseButton, div,
    prelude::FluentBuilder as _, px, relative,
};

use super::{Painter, aligned, link_hint, rgba};
use crate::components::icon::hint;

/// A button closer than this to what is behind it gets an edge.
const APART: f32 = 1.5;

/// What is set on the painter while it draws inside a box.
#[derive(Clone, Copy)]
pub(super) struct Ground {
    /// Color of text that brings none.
    pub(super) ink: Rgba,
    /// The fill behind what is drawn.
    pub(super) fill: AccentColor,
    /// Whether the colors of the mail have to be turned on it.
    pub(super) turned: bool,
}

impl Painter {
    /// A fill of the mail as it is drawn here.
    fn filled(&self, color: AccentColor) -> AccentColor {
        self.shade.map_or(color, |shade| shade.fill(color))
    }

    /// Letters of the mail as they are drawn on what is behind them.
    pub(super) fn letters(&self, color: AccentColor) -> AccentColor {
        match self.shade {
            Some(shade) if self.ground.turned => shade.ink(color, self.ground.fill),
            _ => color,
        }
    }

    /// Takes over a fill for what is drawn on it, and returns the ground before.
    fn stand_on(&mut self, fill: Option<AccentColor>) -> Ground {
        let before = self.ground;
        let Some(asked) = fill else {
            return before;
        };
        let drawn = self.filled(asked);
        let turned = drawn != asked;
        self.ground = Ground {
            ink: if turned {
                self.paper.text
            } else {
                rgba(drawn.ink())
            },
            fill: drawn,
            turned,
        };
        before
    }

    /// A box with its fill, lines and room inside around what `content` draws.
    pub(super) fn dressed(&mut self, frame: &Frame, content: impl FnOnce(&mut Self) -> Div) -> Div {
        let before = self.stand_on(frame.background);
        let ground = self.ground;
        let inner = content(self);
        self.ground = before;
        let (padding, border) = (frame.padding, frame.border);
        let line = frame.border_color.map(|color| {
            let drawn = self.shade.map_or(color, |shade| shade.line(color));
            rgba(drawn)
        });
        let side = |size: u8| px(f32::from(size));
        inner
            .when(frame.background.is_some(), |this| {
                this.bg(rgba(ground.fill)).text_color(ground.ink)
            })
            .when_some(line, |this, line| {
                this.border_color(line)
                    .border_t(side(border.top))
                    .border_r(side(border.right))
                    .border_b(side(border.bottom))
                    .border_l(side(border.left))
            })
            .when(frame.radius > 0, |this| this.rounded(side(frame.radius)))
            .pt(side(padding.top))
            .pr(side(padding.right))
            .pb(side(padding.bottom))
            .pl(side(padding.left))
    }

    /// The width a box may take of the room around it, if it is limited.
    pub(super) fn limit(&self, frame: &Frame) -> Option<f32> {
        let asked = match frame.width {
            Some(Width::Pixels(wide)) => Some(f32::from(wide)),
            Some(Width::Percent(share)) => Some(self.across * f32::from(share) / 100.),
            None => None,
        };
        let most = frame.max_width.map(f32::from);
        asked.into_iter().chain(most).reduce(f32::min)
    }

    /// Narrows a box to its width and puts it where it belongs. `widest` is what its content
    /// wants, for a box that is only as wide as that.
    pub(super) fn placed(&self, element: Div, frame: &Frame, widest: Option<f32>) -> Div {
        let pixels = match frame.width {
            Some(Width::Percent(_)) => None,
            _ => self.limit(frame),
        };
        let fitting = widest.filter(|_| frame.width.is_none());
        let most = pixels.into_iter().chain(fitting).reduce(f32::min);
        let narrowed = most.is_some() || matches!(frame.width, Some(Width::Percent(_)));
        element
            .w_full()
            .when_some(frame.width, |this, width| match width {
                Width::Percent(share) => this.w(relative(f32::from(share) / 100.)),
                Width::Pixels(_) => this,
            })
            .when_some(most, |this, most| this.max_w(px(most)))
            .when(narrowed && frame.place == Align::Center, |this| {
                this.mx_auto()
            })
            .when(narrowed && frame.place == Align::Right, |this| {
                this.ml_auto()
            })
            .mt(px(f32::from(frame.above)))
            .mb(px(f32::from(frame.below)))
    }

    /// Blocks with their looks, as one box.
    pub(super) fn area(&mut self, cell: &Cell) -> Div {
        let frame = cell.frame;
        let outer = self.across;
        let widest =
            (frame.fit && frame.width.is_none()).then(|| self.ruler.framed(cell, outer).want);
        let edges = f32::from(frame.padding.across() + frame.border.across());
        let room = self.limit(&frame).unwrap_or(outer).min(outer);
        self.across = (room - edges).max(0.);
        let area = self.dressed(&frame, |painter| {
            let content = painter.column(&cell.blocks);
            div().flex().flex_col().child(content)
        });
        self.across = outer;
        self.placed(area, &frame, widest)
    }

    pub(super) fn button(&mut self, button: &Button) -> gpui_kit::AnyElement {
        let fill = self.filled(button.fill);
        let asked = button.ink.unwrap_or_else(|| button.fill.ink());
        let words = match self.shade {
            Some(shade) if fill != button.fill => shade.ink(asked, fill),
            _ => asked,
        };
        let link = button.link.clone();
        let label: SharedString = button.label.clone().into();
        if self.inert {
            return aligned(div(), button.align).child(label).into_any_element();
        }
        let accent = self.paper.accent;
        let follow = self.follow.clone();
        // One that was turned, or is as dark as what is behind it, would melt into it.
        let lost = self.shade.is_some() && fill.contrast(self.ground.fill) < APART;
        let edge = if fill == button.fill && !lost {
            gpui_kit::transparent_black()
        } else {
            self.paper.line_strong.into()
        };
        let pressable = BaseButton::new(("mail-button", self.id()))
            .accessibility_label(label.clone())
            .px(px(20.))
            .py(px(8.))
            .rounded(px(self.radius))
            .border_1()
            .border_color(edge)
            .focus_visible(move |style| style.border_color(accent))
            .bg(rgba(fill))
            .text_color(rgba(words))
            .tooltip(hint(link_hint(&link)))
            .on_click(move |_, window, cx| follow(&link, window, cx))
            .child(label);
        aligned(div().flex().flex_col(), button.align)
            .when(button.align == Align::Left, gpui_kit::Styled::items_start)
            .child(pressable)
            .into_any_element()
    }
}
