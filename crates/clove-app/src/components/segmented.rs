//! A row of options of which exactly one is chosen.

use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    App, Bounds, BoxShadow, Div, ElementId, Entity, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, Pixels, Point, RenderOnce, Styled as _, Window, base::Button,
    base::motion::transition, canvas, div, point, prelude::FluentBuilder as _, px,
};

use super::{NORMAL, curve};
use crate::theme::{self, Palette};

type PickHandler<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;

/// Where the options are, from the last frame.
type Places = Entity<Vec<Bounds<Pixels>>>;

/// Segmented control over values of type `T`. The mark of the chosen option slides.
#[derive(IntoElement)]
pub struct Segmented<T: Copy + PartialEq + 'static> {
    id: &'static str,
    options: Vec<(T, &'static str)>,
    selected: T,
    on_pick: PickHandler<T>,
    vertical: bool,
    off: Option<T>,
}

impl<T: Copy + PartialEq + 'static> Segmented<T> {
    /// `on_pick` receives the value of the clicked option.
    pub fn new(
        id: &'static str,
        options: &[(T, &'static str)],
        selected: T,
        on_pick: impl Fn(T, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            options: options.to_vec(),
            selected,
            on_pick: Rc::new(on_pick),
            vertical: false,
            off: None,
        }
    }

    /// Dims one option and takes no click on it, for one that does not work here.
    #[must_use]
    pub fn disabled(mut self, value: Option<T>) -> Self {
        self.off = value;
        self
    }

    /// Stacks the options, for a list of pages.
    #[must_use]
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }
}

/// Lies over its parent and tells `note` where that is, without taking any room.
fn measure(note: impl Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static) -> impl IntoElement {
    let prepaint = move |bounds, window: &mut Window, cx: &mut App| note(bounds, window, cx);
    canvas(prepaint, |_, (), _, _| {})
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

/// Notes where option `at` is, seen from `origin`, and draws again if that changed.
fn noted(places: &Places, at: usize, origin: &Rc<Cell<Point<Pixels>>>) -> impl IntoElement + use<> {
    let (places, origin) = (places.clone(), Rc::clone(origin));
    measure(move |bounds, window, cx| {
        let seen = Bounds::new(bounds.origin - origin.get(), bounds.size);
        if places.read(cx).get(at) == Some(&seen) {
            return;
        }
        places.update(cx, |places, _| {
            places.resize(places.len().max(at + 1), Bounds::default());
            places[at] = seen;
        });
        window.request_animation_frame();
    })
}

/// What lifts the chosen option off the others.
fn lifted(mark: Div, c: &Palette, radius: f32) -> Div {
    let shadow = BoxShadow {
        color: c.shadow.into(),
        offset: point(px(0.), px(1.)),
        blur_radius: px(3.),
        spread_radius: px(0.),
        inset: false,
    };
    mark.rounded(px(radius)).bg(c.float).shadow(vec![shadow])
}

/// One option to press, without the mark of the chosen one.
fn segment(
    id: (&'static str, usize),
    label: &'static str,
    (selected, off): (bool, bool),
    c: &Palette,
) -> Button {
    let accent = c.accent;
    Button::new(id)
        .accessibility_label(label)
        .selected(selected)
        .px(px(11.))
        .border_1()
        .border_color(gpui_kit::transparent_black())
        .focus_visible(move |style| style.border_color(accent))
        .font_weight(FontWeight::MEDIUM)
        .text_color(if selected { c.text } else { c.muted })
        .disabled(off)
        .when(off, |this| this.opacity(0.45))
        .child(label)
}

impl<T: Copy + PartialEq + 'static> RenderOnce for Segmented<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let (c, radius) = (theme.colors.clone(), theme.radii.control);
        let key = ElementId::Name(format!("{}-places", self.id).into());
        let places: Places = window.use_keyed_state(key, cx, |_, _| Vec::new());
        let chosen = self.options.iter().position(|(v, _)| *v == self.selected);
        let place = chosen.and_then(|at| places.read(cx).get(at).copied());
        let mark = place.map(|place| {
            let at = transition((self.id, "mark"), place, curve(NORMAL), window, cx);
            let mark = div()
                .absolute()
                .left(at.origin.x)
                .top(at.origin.y)
                .w(at.size.width)
                .h(at.size.height);
            lifted(mark, &c, radius)
        });
        // Until the places are known the chosen option carries the mark itself.
        let slides = mark.is_some();
        let origin = Rc::new(Cell::new(Point::default()));
        let first = Rc::clone(&origin);
        let (vertical, off) = (self.vertical, self.off);
        let segments = self.options.into_iter().enumerate().map(|(index, option)| {
            let (value, label) = option;
            let selected = value == self.selected;
            let on_pick = Rc::clone(&self.on_pick);
            let button = segment((self.id, index), label, (selected, off == Some(value)), &c)
                .h(px(if vertical { 28. } else { 24. }))
                .when(vertical, |this| this.w_full().justify_start())
                .rounded(px(radius))
                .on_click(move |_, window, cx| on_pick(value, window, cx));
            let under = (selected && !slides)
                .then(|| lifted(div().absolute().top_0().left_0().size_full(), &c, radius));
            div()
                .relative()
                .flex()
                .when(vertical, gpui_kit::Styled::flex_col)
                .children(under)
                .child(button)
                .child(noted(&places, index, &origin))
        });
        let segments: Vec<_> = segments.collect();
        div()
            .relative()
            .flex()
            .when(self.vertical, gpui_kit::Styled::flex_col)
            .flex_shrink_0()
            .gap(px(2.))
            .p(px(3.))
            .rounded(px(radius))
            .bg(c.bg)
            // First, so that the options below know where it is.
            .child(measure(move |bounds, _, _| first.set(bounds.origin)))
            .children(mark)
            .children(segments)
    }
}
