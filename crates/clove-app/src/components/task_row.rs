//! A line of the start page: a box to tick off, the sign of the address, sender and subject,
//! and the day at the right. The open line also shows what the mail says, why it is there
//! and what can be done with it.

use gpui_kit::{
    AnyElement, App, ClickEvent, Div, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _,
    Svg, Window, base::Button, base::TestSupportExt as _, div, px,
};

use super::{
    Tick,
    icon::hint,
    shown::{shown, shown_lines},
    spoken::spoken,
    tick_box,
};
use super::{cut_line, cut_small, folded};
use crate::theme::{self, Palette};

/// Height of a closed line.
const LINE: f32 = 40.;
/// How far the text of the open line is set in, under sender and subject.
const INSET: f32 = 57.;
/// A bit more than what the open line says below, to unfold up to.
const MORE: f32 = 140.;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// What the open line says below its first one.
pub struct TaskMore {
    /// Its sentence that matters most in quotation marks, else its first words.
    pub opening: SharedString,
    /// Why it is important.
    pub reason: Option<SharedString>,
    /// What can be done with it.
    pub buttons: Vec<AnyElement>,
    /// How far it has unfolded, 1 once it is all there.
    pub unfolded: f32,
}

/// One important mail.
#[derive(IntoElement)]
pub struct TaskRow {
    number: u64,
    title: SharedString,
    date: SharedString,
    sign: Svg,
    /// Said for the sign.
    address: SharedString,
    more: Option<TaskMore>,
    /// Said for the box.
    done: SharedString,
    on_done: ClickHandler,
    on_click: ClickHandler,
}

impl TaskRow {
    /// A line with sender and subject in `title`. `on_click` opens it, `on_done` ticks it
    /// off; `done` is what the box is called.
    pub fn new(
        number: u64,
        (title, date): (impl Into<SharedString>, impl Into<SharedString>),
        (sign, address): (Svg, impl Into<SharedString>),
        done: impl Into<SharedString>,
        on_done: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            number,
            title: shown(title.into()),
            date: date.into(),
            sign,
            address: shown(address.into()),
            more: None,
            done: done.into(),
            on_done: Box::new(on_done),
            on_click: Box::new(on_click),
        }
    }

    /// Opens the line.
    #[must_use]
    pub fn open(mut self, more: Option<TaskMore>) -> Self {
        self.more = more;
        self
    }
}

/// The box in front of a line. Its click is not one on the line.
fn done_box(number: u64, label: SharedString, on_done: ClickHandler, cx: &App) -> Button {
    Button::new(("done", number))
        .focusable(false)
        .accessibility_label(label.clone())
        .tooltip(hint(label))
        .size(px(21.))
        .flex_shrink_0()
        .on_click(move |event, window, cx| {
            cx.stop_propagation();
            on_done(event, window, cx);
        })
        .child(tick_box(Tick::Off, false, cx))
}

/// The first line: box, sign, sender with subject and the day.
fn head(box_: Button, sign: Svg, title: SharedString, date: SharedString, c: &Palette) -> Div {
    div()
        .w_full()
        .h(px(LINE))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(box_)
        .child(sign.size(px(15.)))
        .child(
            cut_line()
                .flex_1()
                .font_weight(FontWeight::MEDIUM)
                .text_color(c.text)
                .child(title),
        )
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(12.))
                .text_color(c.text)
                .child(date),
        )
}

/// What stands below the first line of the open one.
fn below(more: TaskMore, c: &Palette) -> Div {
    let opening = (!more.opening.is_empty()).then(|| {
        div()
            .id("task-opening")
            .test_support()
            .aria_label(more.opening.clone())
            .line_clamp(2)
            .text_color(c.muted)
            .child(shown_lines(more.opening))
    });
    let reason = more.reason.map(|reason| {
        cut_small()
            .text_size(px(12.))
            .text_color(c.important)
            .child(shown(reason))
    });
    div()
        .pl(px(INSET))
        .pb(px(4.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .children(opening)
        .children(reason)
        .child(
            div()
                .mt(px(4.))
                .flex()
                .items_center()
                .gap(px(8.))
                .children(more.buttons),
        )
}

impl RenderOnce for TaskRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let (c, radius) = (theme.colors.clone(), theme.radii.row);
        let id = ElementId::from(("task", self.number));
        let said = spoken([
            self.title.as_ref(),
            self.date.as_ref(),
            self.address.as_ref(),
        ]);
        let box_ = done_box(self.number, self.done, self.on_done, cx);
        let head = head(box_, self.sign, self.title, self.date, &c);
        let Some(more) = self.more else {
            return Button::new(id)
                .focusable(false)
                .accessibility_label(said)
                .w_full()
                .h(px(LINE))
                .flex_shrink_0()
                .px(px(10.))
                .rounded(px(radius))
                .hover(move |style| style.bg(c.control))
                .on_click(self.on_click)
                .child(head)
                .into_any_element();
        };
        let unfolded = more.unfolded;
        let below_of = below(more, &c);
        div()
            .id(id)
            .test_support()
            .aria_label(said)
            .w_full()
            .flex_shrink_0()
            .px(px(10.))
            .pb(px(8.))
            .rounded(px(radius))
            .bg(c.control)
            .child(head)
            .child(folded(below_of, unfolded, MORE))
            .into_any_element()
    }
}
