//! A line for recipients: a chip for each, the field for the next one and the known people
//! that fit what is typed.

use std::rc::Rc;

use gpui_kit::{
    App, ElementId, Entity, Focusable as _, FontWeight, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement as _, RenderOnce, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, anchored, base::TestSupportExt as _, component::input::Input, deferred,
    div, prelude::FluentBuilder as _, px,
};

use super::{
    FieldState, floating,
    icon::{hint, icon},
    shown::shown,
    text_menu::field_menu,
};
use crate::{strings, theme};

/// One recipient that is settled.
pub struct RecipientChip {
    /// The name, or the address without one.
    pub label: SharedString,
    /// Said when the pointer rests on it.
    pub address: SharedString,
    /// It is no address that a mail could go to.
    pub wrong: bool,
}

/// Somebody who is offered.
pub struct Suggestion {
    /// Empty without one.
    pub name: SharedString,
    /// The address.
    pub address: SharedString,
}

type IndexHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// The chips, the input and the list below them. The view decides what the keys do.
#[derive(IntoElement)]
pub struct RecipientField {
    id: &'static str,
    label: SharedString,
    state: Entity<FieldState>,
    chips: Vec<RecipientChip>,
    suggestions: Vec<Suggestion>,
    highlighted: usize,
    on_remove: IndexHandler,
    on_pick: IndexHandler,
    on_forget: IndexHandler,
}

impl RecipientField {
    /// `id` names the input for tests and scripts.
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        state: &Entity<FieldState>,
    ) -> Self {
        let nothing: IndexHandler = Rc::new(|_, _, _| {});
        Self {
            id,
            label: label.into(),
            state: state.clone(),
            chips: Vec::new(),
            suggestions: Vec::new(),
            highlighted: 0,
            on_remove: Rc::clone(&nothing),
            on_pick: Rc::clone(&nothing),
            on_forget: nothing,
        }
    }

    /// The recipients that are settled; `on_remove` gets the place of one to take away.
    #[must_use]
    pub fn chips(
        mut self,
        chips: Vec<RecipientChip>,
        on_remove: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.chips = chips;
        self.on_remove = Rc::new(on_remove);
        self
    }

    /// The list below, with the one at `highlighted` marked. `on_pick` takes one over,
    /// `on_forget` never offers it again.
    #[must_use]
    pub fn suggestions(
        mut self,
        suggestions: Vec<Suggestion>,
        highlighted: usize,
        on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
        on_forget: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.suggestions = suggestions;
        self.highlighted = highlighted;
        self.on_pick = Rc::new(on_pick);
        self.on_forget = Rc::new(on_forget);
        self
    }

    fn part(&self, part: &str, index: usize) -> ElementId {
        let number = u64::try_from(index).unwrap_or_default();
        ElementId::NamedInteger(format!("{}-{part}", self.id).into(), number)
    }

    fn chip(&self, index: usize, chip: &RecipientChip, cx: &App) -> impl IntoElement + use<> {
        let theme = theme::current(cx);
        let (c, radius) = (theme.colors.clone(), theme.radii.control);
        let remove = Rc::clone(&self.on_remove);
        let cross = div()
            .id(self.part("remove", index))
            .test_support()
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                // The keyboard stays in the field.
                window.prevent_default();
                cx.stop_propagation();
                remove(index, window, cx);
            })
            .tooltip(hint(strings::REMOVE_RECIPIENT.into()))
            .child(icon("close", c.muted));
        div()
            .id(self.part("chip", index))
            .test_support()
            .aria_label(chip.address.clone())
            .h(px(22.))
            .max_w_full()
            .pl(px(8.))
            .pr(px(2.))
            .flex()
            .items_center()
            .gap(px(2.))
            .rounded(px(radius))
            .border_1()
            .border_color(if chip.wrong { c.bad } else { c.line })
            .bg(c.control_hover)
            .tooltip(hint(shown(chip.address.clone())))
            .child(div().min_w_0().truncate().child(shown(chip.label.clone())))
            .child(cross)
    }

    fn row(&self, index: usize, offered: &Suggestion, cx: &App) -> impl IntoElement + use<> {
        let theme = theme::current(cx);
        let (c, radius) = (theme.colors.clone(), theme.radii.control);
        let (pick, forget) = (Rc::clone(&self.on_pick), Rc::clone(&self.on_forget));
        let marked = index == self.highlighted;
        let name = (!offered.name.is_empty()).then(|| {
            div()
                .flex_shrink_0()
                .max_w(px(180.))
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .child(shown(offered.name.clone()))
        });
        let drop = div()
            .id(self.part("forget", index))
            .test_support()
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
                forget(index, window, cx);
            })
            .tooltip(hint(strings::FORGET_SUGGESTION.into()))
            .child(icon("close", c.muted));
        div()
            .id(self.part("suggestion", index))
            .test_support()
            .aria_label(offered.address.clone())
            .aria_selected(marked)
            .h(px(30.))
            .px(px(8.))
            .flex()
            .items_center()
            .gap(px(8.))
            .rounded(px(radius))
            .when(marked, |this| this.bg(c.control_hover))
            .hover(move |style| style.bg(c.control_hover))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.prevent_default();
                pick(index, window, cx);
            })
            .children(name)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(c.muted)
                    .child(shown(offered.address.clone())),
            )
            .child(drop)
    }

    fn list(&self, cx: &App) -> impl IntoElement + use<> {
        let rows = self.suggestions.iter().enumerate();
        let rows: Vec<_> = rows.map(|(i, offered)| self.row(i, offered, cx)).collect();
        let card = floating(cx)
            .w(px(440.))
            .p(px(4.))
            .mt(px(2.))
            .flex()
            .flex_col()
            .children(rows);
        deferred(anchored().snap_to_window().child(card)).with_priority(1)
    }
}

impl RenderOnce for RecipientField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let (c, radius) = (theme.colors.clone(), theme.radii.control);
        let focus = self.state.read(cx).focus_handle(cx);
        let focused = focus.is_focused(window);
        let chips = self.chips.iter().enumerate();
        let chips: Vec<_> = chips.map(|(i, chip)| self.chip(i, chip, cx)).collect();
        let list = (!self.suggestions.is_empty()).then(|| self.list(cx));
        let input = div()
            .id(self.id)
            .test_support()
            .flex_1()
            .min_w(px(180.))
            .child(
                Input::new(&self.state)
                    .aria_label(self.label.clone())
                    .context_menu(field_menu(&self.state))
                    .appearance(false),
            );
        let line = div()
            .min_h(px(32.))
            .px(px(2.))
            .py(px(3.))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(4.))
            .rounded(px(radius))
            .border_1()
            .border_color(if focused { c.accent } else { c.line })
            .bg(c.bg)
            // A click anywhere in the line goes on writing.
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.prevent_default();
                focus.focus(window, cx);
            })
            .children(chips)
            .child(input);
        // The list hangs from a place of its own below the line, or it would lie over it.
        let below = list.map(|list| div().h_0().child(list));
        div().flex().flex_col().child(line).children(below)
    }
}
