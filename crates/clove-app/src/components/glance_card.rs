//! "At a glance": sentences of a mail in quotation marks, each a way to its place in it. The
//! marks and the hint of the heading say that the sender speaks here, not the app.

use std::rc::Rc;

use gpui_kit::{
    App, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, base::Button,
    base::TestSupportExt as _, div, px, relative,
};

use super::{icon::hint, shown::shown, told};
use crate::{strings, theme};

type PickHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// The sentences of a mail that matter most.
#[derive(IntoElement)]
pub struct GlanceCard {
    sentences: Vec<SharedString>,
    on_pick: PickHandler,
}

impl GlanceCard {
    /// `on_pick` is told which sentence was clicked, counted from 0.
    pub fn new(
        sentences: impl IntoIterator<Item = SharedString>,
        on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            sentences: sentences.into_iter().map(shown).collect(),
            on_pick: Rc::new(on_pick),
        }
    }
}

/// One sentence as a button over the whole width, its words on as many lines as they need.
fn line(at: usize, sentence: &str, on_pick: PickHandler, cx: &App) -> impl IntoElement {
    let theme = theme::current(cx);
    let (hover, accent) = (theme.colors.control, theme.colors.accent);
    let open = strings::QUOTE_OPEN.get();
    let close = strings::QUOTE_CLOSE.get();
    let quoted = SharedString::from(format!("{open}{sentence}{close}"));
    Button::new(("glance", at))
        .accessibility_label(quoted.clone())
        .w_full()
        .h_auto()
        .justify_start()
        .px(px(6.))
        .py(px(4.))
        .rounded(px(theme.radii.row))
        .border_1()
        .border_color(gpui_kit::transparent_black())
        .focus_visible(move |style| style.border_color(accent))
        .hover(move |style| style.bg(hover))
        .on_click(move |_, window, cx| on_pick(at, window, cx))
        .child(
            div()
                .w_full()
                .min_w_0()
                .line_height(relative(1.45))
                .child(quoted),
        )
}

impl RenderOnce for GlanceCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let c = theme.colors.clone();
        let radius = theme.radii.control;
        let title = strings::GLANCE.get();
        let explained = strings::GLANCE_HINT.get();
        let heading = told(div().id("glance-heading"), format!("{title}. {explained}"))
            .px(px(6.))
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(c.muted)
            .tooltip(hint(explained.into()))
            .child(title);
        let sentences = self.sentences.iter().enumerate();
        let sentences = sentences.map(|(at, one)| line(at, one, Rc::clone(&self.on_pick), cx));
        div()
            .id("glance-card")
            .test_support()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(2.))
            .px(px(8.))
            .py(px(10.))
            .rounded(px(radius))
            .border_1()
            .border_color(c.line)
            .child(div().flex().child(heading))
            .children(sentences)
    }
}
