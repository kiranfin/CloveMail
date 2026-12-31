//! The small card that says why something is where it is: each sign with what it weighs, the
//! sum, and what can be said about it.

use std::rc::Rc;

use gpui_kit::{
    Anchor, AnyElement, App, Div, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Point, RenderOnce, SharedString, Stateful, Styled as _, Window,
    anchored, base::TestSupportExt as _, deferred, div, point, px,
};

use super::{ActionButton, NORMAL, arrived, floating, said, shown::shown};
use crate::theme::{self, Palette};

/// Wide enough for the longest sign.
const WIDTH: f32 = 300.;

type CloseHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Why a mail is where it is.
#[derive(IntoElement)]
pub struct WhyCard {
    title: SharedString,
    lines: Vec<(SharedString, Option<i32>)>,
    total: Option<(SharedString, i32)>,
    buttons: Vec<ActionButton>,
    at: Point<Pixels>,
    focus: FocusHandle,
    on_close: CloseHandler,
}

impl WhyCard {
    /// A card at `at`. The caller focuses `focus` when it opens it; `on_close` is called on
    /// Escape and on a click beside it.
    pub fn new(
        title: impl Into<SharedString>,
        at: Point<Pixels>,
        focus: &FocusHandle,
        on_close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            lines: Vec::new(),
            total: None,
            buttons: Vec::new(),
            at,
            focus: focus.clone(),
            on_close: Rc::new(on_close),
        }
    }

    /// Adds a sign, with what it weighs if it does not decide alone.
    #[must_use]
    pub fn line(mut self, text: impl Into<SharedString>, points: Option<i32>) -> Self {
        self.lines.push((shown(text.into()), points));
        self
    }

    /// The sum below the signs.
    #[must_use]
    pub fn total(mut self, label: impl Into<SharedString>, points: i32) -> Self {
        self.total = Some((label.into(), points));
        self
    }

    /// What can be said about it, side by side.
    #[must_use]
    pub fn buttons(mut self, buttons: impl IntoIterator<Item = ActionButton>) -> Self {
        self.buttons.extend(buttons);
        self
    }
}

/// One sign or the sum: the words at the left, the points at the right.
fn row(at: usize, text: SharedString, points: Option<String>, c: &Palette) -> Stateful<Div> {
    div()
        // Two signs can weigh the same.
        .id(("why-row", at))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .py(px(5.))
        .child(said(text).min_w_0())
        .children(points.map(|points| {
            said(points)
                .flex_shrink_0()
                .text_size(px(12.))
                .text_color(c.muted)
        }))
}

impl RenderOnce for WhyCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let sum_at = self.lines.len();
        let lines = self.lines.into_iter().enumerate();
        let lines = lines.map(|(at, (text, points))| {
            let points = points.map(|points| format!("{points:+}"));
            row(at, text, points, &c)
        });
        let total = self.total.map(|(label, points)| {
            row(sum_at, label, Some(points.to_string()), &c)
                .mt(px(4.))
                .pt(px(9.))
                .border_t_1()
                .border_color(c.line)
                .font_weight(FontWeight::SEMIBOLD)
        });
        let buttons = div().flex().gap(px(8.)).pt(px(10.)).children(self.buttons);
        let (escape, outside) = (Rc::clone(&self.on_close), self.on_close);
        let shown = arrived("why-in", NORMAL, window, cx);
        let card: AnyElement = floating(cx)
            .opacity(shown)
            .relative()
            .top(px(14. * (1. - shown)))
            .bg(c.float)
            .id("why-card")
            .test_support()
            .track_focus(&self.focus)
            .w(px(WIDTH))
            .p(px(14.))
            .flex()
            .flex_col()
            .child(
                said(self.title)
                    .pb(px(6.))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .children(lines)
            .children(total)
            .child(buttons)
            .on_key_down(move |event, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    escape(window, cx);
                }
            })
            .on_mouse_down_out(move |_, window, cx| outside(window, cx))
            .into_any_element();
        // Above the pointer, where neither the tooltip nor the lines below are in the way.
        let at = point(self.at.x, self.at.y - px(20.));
        let place = anchored().anchor(Anchor::BottomLeft).position(at);
        deferred(place.snap_to_window().child(card)).with_priority(1)
    }
}
