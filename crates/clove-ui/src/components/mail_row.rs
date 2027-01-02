//! One mail of a list: a dot while it is unread, the initials of its sender with the color of
//! the address it came to, sender and subject, and when it came.

use gpui_kit::{
    App, AppContext as _, ClickEvent, Div, ElementId, FontWeight, InteractiveElement as _,
    IntoElement, MouseButton, MouseDownEvent, ParentElement as _, Pixels, Point, RenderOnce, Rgba,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, base::Button, div,
    prelude::FluentBuilder as _, px,
};

use super::{
    DragChip, Finding,
    avatar::avatar_of,
    icon::icon,
    marked::marked,
    shown::shown,
    spoken::spoken,
    tick_box::{Tick, tick_box},
};
use crate::theme::{self, Palette};

/// Height of every row, so that a long list only has to draw what is on screen.
pub const MAIL_ROW: f32 = 64.;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
/// Makes the row something that can be dragged.
type Carry = Box<dyn FnOnce(Button) -> Button>;
type MenuHandler = Box<dyn Fn(Point<Pixels>, &mut Window, &mut App)>;

/// What a row says. Sender and subject come from strangers and are cleaned before they are
/// drawn.
pub struct MailLines {
    /// Name or address of the sender.
    pub sender: SharedString,
    /// Whose initials stand in the circle. Empty if nobody is known.
    pub person: SharedString,
    /// The subject.
    pub subject: SharedString,
    /// When it came.
    pub date: SharedString,
    /// Name of the address it came to.
    pub address: SharedString,
    /// The color and the glyph of the sign of that address, where the list holds mails of
    /// several.
    pub mark: Option<(Rgba, &'static str)>,
    /// The folder it lies in, where the list holds mails of several.
    pub folder: Option<SharedString>,
}

/// A row of a mail list.
#[derive(IntoElement)]
pub struct MailRow {
    id: ElementId,
    lines: MailLines,
    /// Said in front of the rest while the mail is unread.
    unread: Option<SharedString>,
    selected: bool,
    /// Whether the box in front is ticked, `None` for a row without one.
    ticked: Option<bool>,
    /// The words marked in the sender and in the subject.
    marks: (Finding, Finding),
    /// Said for the sign of a mail with files.
    files: Option<SharedString>,
    /// Said for the sign of a mail with a star.
    star: Option<SharedString>,
    /// Said for the sign of a mail that looks like spam.
    spam: Option<SharedString>,
    /// Whether the keys of the list are on it.
    cursor: bool,
    on_click: ClickHandler,
    on_menu: Option<MenuHandler>,
    carry: Option<Carry>,
}

impl MailRow {
    /// A row that calls `on_click`.
    pub fn new(
        id: impl Into<ElementId>,
        lines: MailLines,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            lines,
            unread: None,
            selected: false,
            ticked: None,
            cursor: false,
            marks: (Finding::default(), Finding::default()),
            files: None,
            star: None,
            spam: None,
            on_click: Box::new(on_click),
            on_menu: None,
            carry: None,
        }
    }

    /// Called when the right button goes down, with the place for the menu.
    #[must_use]
    pub fn on_menu(
        mut self,
        on_menu: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_menu = Some(Box::new(on_menu));
        self
    }

    /// Puts a box in front of the row, ticked or not, where rows are picked that way.
    #[must_use]
    pub fn tickable(mut self, ticked: Option<bool>) -> Self {
        self.ticked = ticked;
        self
    }

    /// Marks it as not read yet; `word` is what a screen reader says for that.
    #[must_use]
    pub fn unread(mut self, unread: bool, word: impl Into<SharedString>) -> Self {
        self.unread = unread.then(|| word.into());
        self
    }

    /// Marks found words in the sender and in the subject.
    #[must_use]
    pub fn found(mut self, sender: Finding, subject: Finding) -> Self {
        self.marks = (sender, subject);
        self
    }

    /// Shows the sign of a mail with files; `word` is what a screen reader says for it.
    #[must_use]
    pub fn files(mut self, files: bool, word: impl Into<SharedString>) -> Self {
        self.files = files.then(|| word.into());
        self
    }

    /// Shows the star of a starred mail; `word` is what a screen reader says for it.
    #[must_use]
    pub fn starred(mut self, star: bool, word: impl Into<SharedString>) -> Self {
        self.star = star.then(|| word.into());
        self
    }

    /// Shows the sign of a mail that looks like spam; `word` is what a screen reader says.
    #[must_use]
    pub fn spam(mut self, spam: bool, word: impl Into<SharedString>) -> Self {
        self.spam = spam.then(|| word.into());
        self
    }

    /// Lets the row be dragged with `value`; `label` follows the pointer.
    #[must_use]
    pub fn carried<T: Clone + 'static>(mut self, value: T, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.carry = Some(Box::new(move |row: Button| {
            row.on_drag(value, move |_, grab, _, cx| {
                let chip = DragChip::new(label.clone(), grab);
                cx.new(|_| chip)
            })
        }));
        self
    }

    /// Marks the chosen row; `cursor` rings it while the list has the keyboard.
    #[must_use]
    pub fn selected(mut self, selected: bool, cursor: bool) -> Self {
        self.selected = selected;
        self.cursor = selected && cursor;
        self
    }

    /// Rings the row the keys stand on, also while it is not picked.
    #[must_use]
    pub fn ringed(mut self, ringed: bool) -> Self {
        self.cursor = ringed;
        self
    }
}

/// The text of a line, which gives way to what stands at its right.
fn line(text: SharedString, found: &Finding, mark: Rgba) -> Div {
    let ranges = found.in_text(&text);
    let text = marked(text, ranges, mark);
    div().flex_1().min_w_0().truncate().child(text)
}

/// A short quiet note at the right of a line.
fn note(text: SharedString, c: &Palette) -> Div {
    div()
        .flex_shrink_0()
        .max_w(px(120.))
        .truncate()
        .text_size(px(12.))
        .text_color(c.muted)
        .child(text)
}

/// What a row says besides its lines.
struct Extras {
    unread: Option<SharedString>,
    marks: (Finding, Finding),
    files: Option<SharedString>,
    star: Option<SharedString>,
    spam: Option<SharedString>,
}

/// The two lines of a row, and the sentence a screen reader says for them.
fn text(lines: MailLines, extras: &Extras, c: &Palette) -> (Div, SharedString) {
    let sender = shown(lines.sender);
    let subject = shown(lines.subject);
    let address = shown(lines.address);
    let folder = lines.folder.map(shown);
    let said = spoken([
        extras.unread.as_deref().unwrap_or_default(),
        &sender,
        &subject,
        &lines.date,
        &address,
        folder.as_deref().unwrap_or_default(),
        extras.files.as_deref().unwrap_or_default(),
        extras.star.as_deref().unwrap_or_default(),
        extras.spam.as_deref().unwrap_or_default(),
    ]);
    let mark = c.found(false);
    let title = line(subject, &extras.marks.1, mark);
    let name = line(sender, &extras.marks.0, mark).when(extras.unread.is_some(), |this| {
        this.font_weight(FontWeight::SEMIBOLD)
    });
    let clip = extras
        .files
        .is_some()
        .then(|| icon("clip", c.muted).size(px(13.)));
    let first = div().flex().items_center().gap(px(8.)).child(name);
    let star = extras
        .star
        .is_some()
        .then(|| icon("star", c.important).size(px(13.)));
    let spam = extras
        .spam
        .is_some()
        .then(|| icon("spam", c.important).size(px(13.)));
    let first = first.children(spam).children(star).children(clip);
    let second = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(title.text_color(if extras.unread.is_some() {
            c.text
        } else {
            c.muted
        }))
        .children(folder.map(|folder| note(folder, c)));
    let both = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .line_height(px(20.))
        .child(first.child(note(lines.date, c)))
        .child(second);
    (both, said)
}

/// The dot in front of a mail that is not read yet.
fn dot(unread: bool, c: &Palette) -> Div {
    div()
        .size(px(6.))
        .flex_shrink_0()
        .rounded(px(3.))
        .when(unread, |this| this.bg(c.accent))
}

fn on_right_click(row: Button, on_menu: MenuHandler) -> Button {
    row.on_mouse_down(
        MouseButton::Right,
        move |event: &MouseDownEvent, window, cx| {
            // The row must not take the keyboard from the menu it opens.
            window.prevent_default();
            on_menu(event.position, window, cx);
        },
    )
}

impl RenderOnce for MailRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let (c, radius) = (theme.colors.clone(), theme.radii.row);
        let selected = self.selected;
        let dot = dot(self.unread.is_some(), &c);
        let extras = Extras {
            unread: self.unread,
            marks: self.marks,
            files: self.files,
            star: self.star,
            spam: self.spam,
        };
        let behind = if selected { c.selection } else { c.panel };
        let address = self
            .lines
            .mark
            .map(|mark| (self.lines.address.clone(), mark));
        let face = avatar_of(&self.lines.person, address, behind, cx);
        let (text, said) = text(self.lines, &extras, &c);
        let ticked = self.ticked.map(Tick::of);
        let mark = ticked.map(|tick| div().mx(px(3.)).child(tick_box(tick, selected, cx)));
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
            .when_some(ticked, |this, tick| this.aria_toggled(tick.toggled()))
            .w_full()
            .h(px(MAIL_ROW))
            .flex_shrink_0()
            .justify_start()
            .text_left()
            .pl(px(3.))
            .pr(px(9.))
            .rounded(px(radius))
            .border_1()
            .border_color(ring)
            .hover(move |style| style.bg(if selected { c.selection } else { c.control }))
            .when(selected, |this| this.bg(c.selection))
            .on_click(self.on_click)
            .when_some(self.on_menu, on_right_click)
            .when_some(self.carry, |row, carry| carry(row))
            .children(mark)
            .child(dot)
            .child(div().ml(px(5.)).mr(px(11.)).child(face))
            .child(text)
    }
}
