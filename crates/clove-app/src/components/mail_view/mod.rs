//! A read mail, drawn from its blocks. One with HTML stands on paper of its own, as mails
//! bring their colors with them and count on a light page below. One of plain text brings
//! none and takes those of the app.

mod picture;
mod selectable;
mod text;

use std::{collections::HashMap, rc::Rc, sync::Arc};

use clove_core::{
    AccentColor, ColorScheme,
    mail::LinkTarget,
    mail_html::{Align, Block, Button, Cell, Document, Width},
};
use gpui_kit::{
    AnyElement, App, Div, Image, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Rgba, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    base::Button as BaseButton, div, prelude::FluentBuilder as _, px, relative,
};

pub use picture::picture_of;
pub use text::{InMail, Reveal, Spot};

use super::icon::hint;
use crate::{
    strings, text_size,
    theme::{self, Palette},
};

/// The pictures of a mail that can be shown: those it brought along by their `Content-ID`,
/// those fetched from the web by their address.
pub type Attached = HashMap<String, Arc<Image>>;

/// A mail. Links open in the browser or the mail program, after showing where they lead.
#[derive(IntoElement)]
pub struct MailView {
    mail: Rc<Document>,
    attached: Rc<Attached>,
    plain: bool,
    inert: bool,
    found: InMail,
}

impl MailView {
    /// Draws `mail`, with the pictures it brought along.
    #[must_use]
    pub fn new(mail: Rc<Document>, attached: Rc<Attached>) -> Self {
        Self {
            mail,
            attached,
            plain: false,
            inert: false,
            found: InMail::default(),
        }
    }

    /// Marks the words that were looked for.
    #[must_use]
    pub fn found(mut self, found: InMail) -> Self {
        self.found = found;
        self
    }

    /// Draws the links as plain text, for a mail that must not be followed.
    #[must_use]
    pub fn inert(mut self, inert: bool) -> Self {
        self.inert = inert;
        self
    }

    /// For a mail of plain text: in the colors of the app and without paper.
    #[must_use]
    pub fn plain(mut self) -> Self {
        self.plain = true;
        self
    }
}

impl RenderOnce for MailView {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let accent = theme::current(cx).appearance.accent;
        let paper = if self.plain {
            theme::current(cx).colors.clone()
        } else {
            Palette::load(ColorScheme::Hell, accent)
        };
        let mut painter = Painter {
            ink: paper.text,
            paper,
            attached: self.attached,
            radius: theme::current(cx).radii.control,
            inert: self.inert,
            zoom: text_size::factor(cx),
            room: picture::Room::default(),
            next: 0,
            paragraph: 0,
            met: self.found.before,
            found: self.found,
        };
        let cut = (!self.mail.complete).then(|| {
            div()
                .text_color(painter.paper.muted)
                .child(strings::MAIL_CUT.get())
        });
        let radius = theme::current(cx).radii.panel;
        let ground = painter.paper.panel;
        div()
            .w_full()
            .when(!self.plain, |this| {
                this.p(px(16.)).rounded(px(radius)).bg(ground)
            })
            .text_color(painter.paper.text)
            .text_size(px(14. * painter.zoom))
            .line_height(relative(1.45))
            .child(painter.column(&self.mail.blocks))
            .children(cut)
    }
}

/// What is needed to draw one mail.
struct Painter {
    paper: Palette,
    /// Color of text that brings none, which depends on what is behind it.
    ink: Rgba,
    attached: Rc<Attached>,
    /// Nothing can be followed.
    inert: bool,
    radius: f32,
    /// What every size of text is multiplied by.
    zoom: f32,
    room: picture::Room,
    next: usize,
    /// The number of the paragraph that comes next.
    paragraph: usize,
    found: InMail,
    /// How many matches stand before the one that comes next.
    met: usize,
}

/// What a tooltip says about a link: where it leads, with a warning above if its address can
/// be taken for another one.
fn link_hint(link: &str) -> SharedString {
    let target = LinkTarget::of(link);
    match target.real_host {
        Some(host) => format!("{} {host}\n{}", strings::LINK_REALLY_LEADS, target.address).into(),
        None => target.address.into(),
    }
}

fn rgba(color: AccentColor) -> Rgba {
    gpui_kit::rgb(u32::from_be_bytes([0, color.red, color.green, color.blue]))
}

fn aligned(element: Div, align: Align) -> Div {
    match align {
        Align::Left => element,
        Align::Center => element.text_center().items_center(),
        Align::Right => element.text_right().items_end(),
    }
}

impl Painter {
    /// A number nothing else in this mail has, for element ids.
    fn id(&mut self) -> usize {
        self.next += 1;
        self.next
    }

    /// Blocks one below the other. Pictures that follow each other stand side by side.
    fn column(&mut self, blocks: &[Block]) -> Div {
        let mut column = div().w_full().min_w_0().flex().flex_col().gap(px(8.));
        let mut rest = blocks;
        while let Some(first) = rest.first() {
            let pictures = rest
                .iter()
                .take_while(|b| matches!(b, Block::Picture(_)))
                .count();
            if pictures > 1 {
                column = column.child(self.picture_row(&rest[..pictures]));
                rest = &rest[pictures..];
            } else {
                column = column.child(self.block(first));
                rest = &rest[1..];
            }
        }
        column
    }

    fn picture_row(&mut self, pictures: &[Block]) -> AnyElement {
        let row = div()
            .flex()
            .flex_wrap()
            .justify_center()
            .items_center()
            .gap(px(8.));
        row.children(pictures.iter().map(|picture| self.block(picture)))
            .into_any_element()
    }

    fn block(&mut self, block: &Block) -> AnyElement {
        match block {
            Block::Text(paragraph) => self.paragraph(paragraph),
            Block::List { ordered, items } => self.list(*ordered, items),
            Block::Quote(blocks) => div()
                .id(("mail-quote", self.id()))
                .role(Role::Group)
                .aria_label(strings::MAIL_QUOTE.get())
                .border_l_2()
                .border_color(self.paper.line_strong)
                .pl(px(12.))
                .child(self.column(blocks))
                .into_any_element(),
            Block::Table(rows) => self.table(rows),
            Block::Frame(cell) => self.area(cell).into_any_element(),
            Block::Picture(picture) => self.picture(picture),
            Block::Button(button) => self.button(button),
            Block::Rule => div()
                .h(px(1.))
                .w_full()
                .bg(self.paper.line)
                .into_any_element(),
        }
    }

    fn list(&mut self, ordered: bool, items: &[Vec<Block>]) -> AnyElement {
        let count = items.len();
        let entries: Vec<_> = items
            .iter()
            .enumerate()
            .map(|(at, blocks)| {
                let marker: SharedString = if ordered {
                    format!("{}.", at + 1).into()
                } else {
                    "•".into()
                };
                let marker = div().w(px(20.)).flex_shrink_0().child(marker);
                let entry = self.column(blocks).flex_1();
                div()
                    .id(("mail-item", self.id()))
                    .role(Role::ListItem)
                    .aria_position_in_set(at + 1)
                    .aria_size_of_set(count)
                    .flex()
                    .gap(px(6.))
                    .child(marker)
                    .child(entry)
            })
            .collect();
        div()
            .id(("mail-list", self.id()))
            .role(Role::List)
            .flex()
            .flex_col()
            .gap(px(4.))
            .children(entries)
            .into_any_element()
    }

    fn table(&mut self, rows: &[Vec<Cell>]) -> AnyElement {
        let rows: Vec<Div> = rows
            .iter()
            .map(|cells| {
                let cells: Vec<Div> = cells.iter().map(|cell| self.cell(cell)).collect();
                div().w_full().flex().gap(px(4.)).children(cells)
            })
            .collect();
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(4.))
            .children(rows)
            .into_any_element()
    }

    /// An area as a column of a row: it takes the share it asks for.
    fn cell(&mut self, cell: &Cell) -> Div {
        let area = self.area(cell);
        let area = area.min_w_0().flex_shrink_1();
        match cell.frame.width {
            Some(Width::Pixels(wide)) => area.flex_grow_1().flex_basis(px(f32::from(wide))),
            Some(Width::Percent(share)) => area
                .flex_grow_0()
                .flex_basis(relative(f32::from(share) / 100.)),
            None => area.flex_1(),
        }
    }

    /// Blocks with their fill, padding and width, in the middle of the room.
    fn area(&mut self, cell: &Cell) -> Div {
        let frame = cell.frame;
        let outer = self.ink;
        if let Some(fill) = frame.background {
            self.ink = rgba(fill.ink());
        }
        let ink = self.ink;
        let content = self.column(&cell.blocks);
        self.ink = outer;
        div()
            .flex()
            .flex_col()
            .w_full()
            .mx_auto()
            .when_some(frame.width, |this, width| match width {
                Width::Pixels(wide) => this.max_w(px(f32::from(wide))),
                Width::Percent(share) => this.w(relative(f32::from(share) / 100.)),
            })
            .when_some(frame.background, |this, fill| {
                this.bg(rgba(fill)).text_color(ink)
            })
            .p(px(f32::from(frame.padding)))
            .child(content)
    }

    fn button(&mut self, button: &Button) -> AnyElement {
        let words = button.ink.unwrap_or_else(|| button.fill.ink());
        let link = button.link.clone();
        let label: SharedString = button.label.clone().into();
        if self.inert {
            return aligned(div(), button.align).child(label).into_any_element();
        }
        let accent = self.paper.accent;
        let pressable = BaseButton::new(("mail-button", self.id()))
            .accessibility_label(label.clone())
            .px(px(20.))
            .py(px(8.))
            .rounded(px(self.radius))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(accent))
            .bg(rgba(button.fill))
            .text_color(rgba(words))
            .tooltip(hint(link_hint(&link)))
            .on_click(move |_, _, cx| cx.open_url(&link))
            .child(label);
        aligned(div().flex().flex_col(), button.align)
            .when(button.align == Align::Left, gpui_kit::Styled::items_start)
            .child(pressable)
            .into_any_element()
    }
}
