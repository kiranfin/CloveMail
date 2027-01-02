//! One draft of the list: who it is for, what about, its first words, and when it was last
//! saved.

use gpui_kit::{
    App, ClickEvent, Div, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Rgba, SharedString, Styled as _, Svg, Window, base::Button,
    div, prelude::FluentBuilder as _, px,
};

use super::{cut_line, shown::shown, spoken::spoken};
use crate::theme;

/// Height of every row, so that all are alike however little a draft holds.
pub const DRAFT_ROW: f32 = 72.;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A row of the list of drafts. Its words may come from the server and are cleaned before
/// they are drawn.
#[derive(IntoElement)]
pub struct DraftRow {
    id: ElementId,
    mark: Svg,
    title: SharedString,
    below: Vec<SharedString>,
    date: SharedString,
    selected: bool,
    /// Whether the keys of the list are on it.
    cursor: bool,
    on_click: ClickHandler,
}

impl DraftRow {
    /// `mark` is that of the sending address, `title` the strongest line.
    pub fn new(
        id: impl Into<ElementId>,
        mark: Svg,
        title: impl Into<SharedString>,
        date: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            mark,
            title: shown(title.into()),
            below: Vec::new(),
            date: date.into(),
            selected: false,
            cursor: false,
            on_click: Box::new(on_click),
        }
    }

    /// Up to two quieter lines, such as the subject and the first words. Empty ones are left
    /// out.
    #[must_use]
    pub fn below(mut self, lines: impl IntoIterator<Item = SharedString>) -> Self {
        let lines = lines.into_iter().filter(|line| !line.is_empty()).take(2);
        self.below = lines.map(shown).collect();
        self
    }

    /// Marks the chosen row; `cursor` rings it while the list has the keyboard.
    #[must_use]
    pub fn selected(mut self, selected: bool, cursor: bool) -> Self {
        self.selected = selected;
        self.cursor = selected && cursor;
        self
    }
}

/// The strongest line with the date at its end, and the quieter ones below.
fn lines(title: SharedString, date: SharedString, below: Vec<SharedString>, muted: Rgba) -> Div {
    let title = cut_line()
        .flex_1()
        .font_weight(FontWeight::MEDIUM)
        .child(title);
    let date = div()
        .flex_shrink_0()
        .text_size(px(12.))
        .text_color(muted)
        .child(date);
    let first = div().flex().items_center().gap(px(8.)).child(title);
    let below = below.into_iter();
    let below = below.map(|line| cut_line().text_color(muted).child(line));
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .line_height(px(20.))
        .child(first.child(date))
        .children(below)
}

impl RenderOnce for DraftRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let (c, radius) = (theme.colors.clone(), theme.radii.row);
        let selected = self.selected;
        let words = [&self.title, &self.date]
            .into_iter()
            .chain(&self.below)
            .map(|word| &**word);
        let said = spoken(words);
        let lines = lines(self.title, self.date, self.below, c.muted);
        let ring = if self.cursor {
            c.accent.into()
        } else {
            gpui_kit::transparent_black()
        };
        Button::new(self.id)
            .focusable(false)
            .accessibility_label(said)
            .when(
                self.cursor,
                gpui_kit::StatefulInteractiveElement::aria_active_descendant,
            )
            .selected(selected)
            .w_full()
            .h(px(DRAFT_ROW))
            .flex_shrink_0()
            .justify_start()
            .text_left()
            .gap(px(10.))
            .px(px(9.))
            .rounded(px(radius))
            .border_1()
            .border_color(ring)
            .hover(move |style| style.bg(if selected { c.selection } else { c.control }))
            .when(selected, |this| this.bg(c.selection))
            .on_click(self.on_click)
            .child(self.mark)
            .child(lines)
    }
}
