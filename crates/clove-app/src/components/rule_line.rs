//! One rule of the list: its number, what it says, whether it runs and what can be done.

use gpui_kit::{
    AnyElement, App, FontWeight, HighlightStyle, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, Styled as _, StyledText, Window,
    base::TestSupportExt as _, div, prelude::FluentBuilder as _, px,
};

use super::{icon::icon, said::told, shown::shown};
use crate::theme;

/// A part of the sentence of a rule; the strong ones are what the user chose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    /// The words.
    pub text: String,
    /// Whether they stand out.
    pub strong: bool,
}

/// A rule as a row.
#[derive(IntoElement)]
pub struct RuleLine {
    id: gpui_kit::ElementId,
    number: usize,
    sentence: Vec<Run>,
    warning: Option<SharedString>,
    controls: Vec<AnyElement>,
}

impl RuleLine {
    /// The sentence may hold words of strangers and is cleaned.
    pub fn new(id: impl Into<gpui_kit::ElementId>, number: usize, sentence: Vec<Run>) -> Self {
        Self {
            id: id.into(),
            number,
            sentence,
            warning: None,
            controls: Vec::new(),
        }
    }

    /// Why the rule does not run, below the sentence.
    #[must_use]
    pub fn warning(mut self, warning: Option<SharedString>) -> Self {
        self.warning = warning.map(shown);
        self
    }

    /// Adds something that can be pressed at the right.
    #[must_use]
    pub fn control(mut self, control: impl IntoElement) -> Self {
        self.controls.push(control.into_any_element());
        self
    }
}

/// The text of the runs and where the strong ones are.
fn styled(sentence: Vec<Run>) -> (SharedString, Vec<(std::ops::Range<usize>, HighlightStyle)>) {
    let strong = HighlightStyle {
        font_weight: Some(FontWeight::SEMIBOLD),
        ..HighlightStyle::default()
    };
    let mut text = String::new();
    let mut looks = Vec::new();
    for run in sentence {
        // Each on its own, so that the places still fit.
        let words = shown(run.text.into());
        let start = text.len();
        text.push_str(&words);
        if run.strong {
            looks.push((start..text.len(), strong));
        }
    }
    (text.into(), looks)
}

impl RenderOnce for RuleLine {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let (c, radius) = (theme.colors.clone(), theme.radii.row);
        let (text, looks) = styled(self.sentence);
        let sentence = told(
            div().id(gpui_kit::ElementId::Name("sentence".into())),
            text.clone(),
        )
        .test_support()
        .child(StyledText::new(text).with_highlights(looks));
        let warning = self.warning.map(|words| {
            let line = told(
                div().id(gpui_kit::ElementId::Name("warning".into())),
                words.clone(),
            )
            .test_support()
            .child(words);
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(12.))
                .text_color(c.important)
                .child(icon("warn", c.important).size(px(13.)))
                .child(line)
        });
        let paused = warning.is_some();
        let words = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(sentence.when(paused, |this| this.text_color(c.muted)))
            .children(warning);
        div()
            .id(self.id)
            .test_support()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(14.))
            .px(px(12.))
            .py(px(10.))
            .rounded(px(radius))
            .border_1()
            .border_color(c.line)
            .child(
                div()
                    .w(px(14.))
                    .flex_shrink_0()
                    .text_color(c.muted)
                    .child(self.number.to_string()),
            )
            .child(words)
            .children(self.controls)
    }
}
