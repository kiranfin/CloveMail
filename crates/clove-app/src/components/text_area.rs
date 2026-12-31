//! A field of many lines, for the text of a mail.

use gpui_kit::{
    App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Styled as _, Window,
    base::TestSupportExt as _,
    component::input::{IndentInline, OutdentInline, Textarea, TextareaState},
    div,
    prelude::FluentBuilder as _,
    px, relative,
};

use super::text_menu::area_menu;
use crate::strings::{Spoken, Text};

/// The content and cursor of a text area. Views own one per area.
pub type AreaState = TextareaState;

/// A new empty area with a greyed out `hint`, which follows the language.
pub fn area_state<T: 'static>(
    hint: Text,
    window: &mut Window,
    cx: &mut Context<T>,
) -> Entity<AreaState> {
    cx.new(|cx| {
        cx.observe_global_in::<Spoken>(window, move |area: &mut AreaState, window, cx| {
            area.set_placeholder(hint.get(), window, cx);
        })
        .detach();
        AreaState::new(window, cx).placeholder(hint.get())
    })
}

/// The area itself, as large as its place.
#[derive(IntoElement)]
pub struct TextArea {
    id: &'static str,
    label: Text,
    state: Entity<AreaState>,
    tab_leaves: bool,
}

impl TextArea {
    /// `id` names the area for tests and scripts.
    #[must_use]
    pub fn new(id: &'static str, label: Text, state: &Entity<AreaState>) -> Self {
        Self {
            id,
            label,
            state: state.clone(),
            tab_leaves: false,
        }
    }

    /// Tab goes on to the next control instead of indenting, as a form needs it.
    #[must_use]
    pub fn tab_leaves(mut self) -> Self {
        self.tab_leaves = true;
        self
    }
}

impl RenderOnce for TextArea {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let field = Textarea::new(&self.state)
            .aria_label(self.label.get())
            .context_menu(area_menu(&self.state))
            .appearance(false)
            .h(relative(1.))
            // As large as the mail is read.
            .text_size(px(14.));
        let area = div().id(self.id).test_support().size_full().child(field);
        area.when(self.tab_leaves, |area| {
            area.capture_action(|_: &IndentInline, window, cx| {
                cx.stop_propagation();
                window.focus_next(cx);
            })
            .capture_action(|_: &OutdentInline, window, cx| {
                cx.stop_propagation();
                window.focus_prev(cx);
            })
        })
    }
}
