//! A read mail, drawn from its blocks. One with HTML stands on paper of its own, as mails
//! bring their colors with them and count on a light page below. In a dark scheme those
//! colors are turned. One of plain text brings none and takes those of the app.

mod boxes;
mod find;
mod measure;
mod picture;
mod selectable;
mod table;
mod text;
mod touch;

use std::{collections::HashMap, rc::Rc, sync::Arc};

use clove_core::{
    AccentColor, ColorScheme,
    mail::LinkTarget,
    mail_html::{Align, Block, Document, Shade},
};
use gpui_kit::{
    AnyElement, App, Div, ElementId, Image, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Rgba, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _, px, relative,
};

pub use find::{matches_in, reveal_in};
pub use picture::picture_of;
pub use text::{InMail, Reveal, Spot};
pub use touch::{Follow, Touch};

use boxes::Ground;
use measure::{Measured, Ruler};

use crate::{
    strings, text_size,
    theme::{self, Palette, opaque},
};

/// The room a mail is taken to have where nothing of it says a width, in pixels.
const USUAL_ROOM: f32 = 700.;

/// How much room a line of text takes, in sizes of its letters. A phone is held closer to
/// the eyes and gets a little more.
const LEADING: f32 = 1.45;
const TOUCH_LEADING: f32 = 1.53;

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
    light: bool,
    found: InMail,
    touch: Option<Rc<Touch>>,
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
            light: false,
            found: InMail::default(),
            touch: None,
        }
    }

    /// Marks the words that were looked for.
    #[must_use]
    pub fn found(mut self, found: InMail) -> Self {
        self.found = found;
        self
    }

    /// Draws the mail for a finger, as `touch` says.
    #[must_use]
    pub fn touch(mut self, touch: Touch) -> Self {
        self.touch = Some(Rc::new(touch));
        self
    }

    /// Draws the links as plain text, for a mail that must not be followed.
    #[must_use]
    pub fn inert(mut self, inert: bool) -> Self {
        self.inert = inert;
        self
    }

    /// Keeps the light paper in a dark scheme, for a mail that looks wrong in dark.
    #[must_use]
    pub fn light(mut self, light: bool) -> Self {
        self.light = light;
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let accent = theme.appearance.accent;
        let dark = !theme.colors.is_light() && !self.light && !self.plain;
        let paper = if self.plain || dark {
            theme.colors.clone()
        } else {
            Palette::load(ColorScheme::Hell, accent)
        };
        let family = theme.appearance.typeface.interface_family();
        let touch = self.touch;
        let zoom = text_size::factor(cx) * touch.as_ref().map_or(1., |touch| touch.larger);
        let ruler = ruler(&self.mail, family.into(), zoom, window, cx);
        let theme = theme::current(cx);
        let (across, follow, leading) = layout(touch.as_deref(), self.plain);
        let mut painter = Painter {
            shade: dark.then(|| Shade::new(opaque(paper.panel))),
            ground: Ground {
                ink: paper.text,
                fill: opaque(paper.panel),
                turned: dark,
            },
            ruler,
            across,
            follow,
            leading,
            touch,
            tables: 0,
            paper,
            attached: self.attached,
            radius: theme.radii.control,
            inert: self.inert,
            zoom,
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
            .line_height(relative(painter.leading))
            .child(painter.column(&self.mail.blocks))
            .children(cut)
    }
}

/// The room a mail has, what its links do and how high its lines are.
fn layout(touch: Option<&Touch>, plain: bool) -> (f32, Follow, f32) {
    // The paper of a mail with colors of its own has room around it.
    let edges = if plain { 0. } else { 32. };
    match touch {
        Some(touch) => (
            (touch.width - edges).max(0.),
            Rc::clone(&touch.follow),
            TOUCH_LEADING,
        ),
        None => (
            USUAL_ROOM,
            Rc::new(|link, _, cx| cx.open_url(link)),
            LEADING,
        ),
    }
}

/// What measures the parts of `mail`, which remembers what it found while the mail is shown.
fn ruler(
    mail: &Rc<Document>,
    family: SharedString,
    zoom: f32,
    window: &mut Window,
    cx: &mut App,
) -> Ruler {
    let key = ElementId::from(("mail-widths", Rc::as_ptr(mail).addr()));
    let kept = window.use_keyed_state(key, cx, |_, _| Rc::new(Measured::new(mail.clone(), zoom)));
    if !kept.read(cx).is_of(mail, zoom) {
        kept.update(cx, |kept, _| {
            *kept = Rc::new(Measured::new(mail.clone(), zoom));
        });
    }
    Ruler {
        system: Rc::clone(window.text_system()),
        family,
        measured: Rc::clone(kept.read(cx)),
    }
}

/// What is needed to draw one mail.
struct Painter {
    paper: Palette,
    /// What is behind what is drawn.
    ground: Ground,
    /// Turns the colors of the mail, in a dark scheme.
    shade: Option<Shade>,
    ruler: Ruler,
    /// The room from left to right, as far as the mail says.
    across: f32,
    /// What a tap on a link does.
    follow: Follow,
    /// The height of a line, in sizes of its letters.
    leading: f32,
    /// Set where a finger reads the mail.
    touch: Option<Rc<Touch>>,
    /// How many tables were drawn, to name their cells.
    tables: usize,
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
            Block::Table(table) => self.table(table),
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
}
