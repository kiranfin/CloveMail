//! One question of a form on the phone: what it is, the field, and what is wrong with it.

use gpui_kit::{
    AnyElement, App, Entity, InteractiveElement as _, IntoElement as _, ParentElement,
    SharedString, Styled as _, base::TestSupportExt as _, component::input::Input, div,
    prelude::FluentBuilder as _, px,
};

use super::sp;
use crate::{components::FieldState, components::icon, theme};

/// The field in `state` below `label`. `end` is a button inside it, `wrong` says what is not
/// right with what was typed. `id` names it for tests.
pub fn asked_field(
    id: &'static str,
    label: impl Into<SharedString>,
    state: &Entity<FieldState>,
    end: Option<AnyElement>,
    wrong: Option<SharedString>,
    cx: &App,
) -> AnyElement {
    let label = label.into();
    let c = &theme::current(cx).colors;
    let bad = c.bad;
    let line = div()
        .id(id)
        .test_support()
        .h(px(52.))
        .pl(px(16.))
        .pr(px(if end.is_some() { 4. } else { 16. }))
        .flex()
        .items_center()
        .gap(px(8.))
        .rounded(px(18.))
        .bg(c.control)
        .border_2()
        .border_color(if wrong.is_some() { bad } else { c.control })
        .text_size(sp(17.))
        .child(
            div().flex_1().min_w_0().child(
                Input::new(state)
                    .aria_label(label.clone())
                    .appearance(false),
            ),
        )
        .children(end);
    let fault = wrong.map(|words| {
        div()
            .px(px(4.))
            .flex()
            .gap(px(8.))
            .text_size(sp(14.))
            .text_color(bad)
            .child(icon("warn", bad).size(px(18.)))
            .child(div().flex_1().min_w_0().child(words))
    });
    div()
        .mx(px(14.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .px(px(4.))
                .text_size(sp(14.))
                .text_color(c.muted)
                .child(label),
        )
        .child(line)
        .when_some(fault, ParentElement::child)
        .into_any_element()
}
