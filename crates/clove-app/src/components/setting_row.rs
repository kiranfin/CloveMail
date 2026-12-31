//! One setting: what it is at the left, what changes it at the right.

use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, Styled as _, Window, div, px,
};

use super::{said::said, shown::shown};
use crate::theme;

/// A line above, a sign if it has one, the title with a note below it and the control.
#[derive(IntoElement)]
pub struct SettingRow {
    id: ElementId,
    title: SharedString,
    note: Option<SharedString>,
    sign: Option<AnyElement>,
    control: Option<AnyElement>,
}

impl SettingRow {
    /// A row that says `title`, which may come from outside, such as a sender. Its texts
    /// stand below `id`, so that rows which say the same stay apart for a screen reader.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: shown(title.into()),
            note: None,
            sign: None,
            control: None,
        }
    }

    /// A quiet second line that says what the setting does.
    #[must_use]
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(shown(note.into()));
        self
    }

    /// A small picture before the title, such as the mark of an address.
    #[must_use]
    pub fn sign(mut self, sign: impl IntoElement) -> Self {
        self.sign = Some(sign.into_any_element());
        self
    }

    /// What changes the setting.
    #[must_use]
    pub fn control(mut self, control: impl IntoElement) -> Self {
        self.control = Some(control.into_any_element());
        self
    }
}

impl RenderOnce for SettingRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = &theme::current(cx).colors;
        let note = self.note.map(|note| {
            said(note)
                .text_size(px(12.))
                .line_height(px(17.))
                .text_color(c.muted)
        });
        let words = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(said(self.title).font_weight(FontWeight::MEDIUM))
            .children(note);
        div()
            .id(self.id)
            .flex_shrink_0()
            .min_h(px(44.))
            .py(px(10.))
            .border_t_1()
            .border_color(c.line)
            .flex()
            .items_center()
            .gap(px(12.))
            .children(self.sign)
            .child(words)
            .children(self.control)
    }
}
