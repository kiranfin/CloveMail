//! What floats at the lower edge: the dock, or what can be done with the shown mails.

use clove_ui::{
    components::icon,
    components::phone::{
        DOCK_HEIGHT, DockSwitch, Tap, dock, dock_area, pill, round_button, wide_button,
    },
    strings, theme,
};
use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, SharedString, Styled as _,
    base::Button, div, px,
};

use super::{
    Phone,
    frame::Room,
    mails::{Change, number},
};
use crate::nav::Page;

impl Phone {
    /// The bar of the current page, if it has one.
    pub(super) fn bottom(&self, room: Room, cx: &mut Context<Self>) -> Option<AnyElement> {
        let bar = match self.nav.page() {
            Page::Search => return None,
            _ if !self.nav.picked.is_empty() => Self::picking_bar(cx),
            Page::Reader(id) => Self::reader_bar(*id, cx),
            _ => self.main_dock(cx),
        };
        Some(dock_area(bar, f32::from(room.low), cx))
    }

    fn main_dock(&self, cx: &mut Context<Self>) -> AnyElement {
        let unread = self.unread(None);
        let page = self.nav.page();
        let places = [
            DockSwitch {
                id: "dock-start",
                label: strings::PHONE_START.into(),
                count: SharedString::default(),
                current: *page == Page::Start,
                on_tap: Self::go(cx, |nav| nav.switch_to(Page::Start)),
            },
            DockSwitch {
                id: "dock-inbox",
                label: strings::INBOX.into(),
                count: number(unread),
                current: matches!(page, Page::Inbox(_)),
                on_tap: Self::go(cx, |nav| nav.switch_to(Page::Inbox(None))),
            },
        ];
        let search = (
            strings::SEARCH.into(),
            Self::go(cx, |nav| nav.open(Page::Search)),
        );
        let compose = (strings::NEW_MAIL.into(), Self::not_yet(cx));
        dock(places, search, compose, cx).into_any_element()
    }

    fn reader_bar(id: u32, cx: &mut Context<Self>) -> AnyElement {
        let put_away = |change| {
            Self::tap(cx, move |this, window, cx| {
                this.change(&[id], change, cx);
                this.back(window, cx);
            })
        };
        let (archive, trash) = (put_away(Change::Archive), put_away(Change::Trash));
        let button = |id, glyph, label: strings::Text, run: Tap| {
            round_button(id, glyph, label, 48., false, run, cx).into_any_element()
        };
        let acts = pill(cx).h(px(DOCK_HEIGHT)).px(px(4.)).children([
            button("act-archive", "archive", strings::ARCHIVE, archive),
            button("act-trash", "trash", strings::DELETE, trash),
            button(
                "act-remind",
                "later",
                strings::PHONE_REMIND,
                Self::not_yet(cx),
            ),
            button("act-more", "more", strings::PHONE_MORE, Self::not_yet(cx)),
        ]);
        let answer = wide_button(
            "act-answer",
            Some("reply"),
            strings::ANSWER,
            true,
            Self::not_yet(cx),
            cx,
        );
        div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .child(acts)
            .child(answer)
            .into_any_element()
    }

    fn picking_bar(cx: &mut Context<Self>) -> AnyElement {
        let colors = theme::current(cx).colors.clone();
        let acts = [
            ("pick-archive", "archive", strings::ARCHIVE, Change::Archive),
            ("pick-trash", "trash", strings::DELETE, Change::Trash),
            ("pick-read", "mail", strings::MARK_READ, Change::Read),
        ];
        let buttons = acts.map(|(id, glyph, label, change)| {
            let run = Self::tap(cx, move |this, _, cx| {
                let picked = this.nav.picked.clone();
                this.change(&picked, change, cx);
            });
            Button::new(id)
                .focusable(false)
                .accessibility_label(label.get())
                .on_click(move |_, window, cx| run(window, cx))
                .flex_1()
                .h(px(60.))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(4.))
                .text_size(clove_ui::components::phone::sp(12.))
                .child(icon(glyph, colors.text).size(px(21.)))
                .child(label.get())
        });
        pill(cx)
            .w_full()
            .px(px(8.))
            .children(buttons)
            .into_any_element()
    }
}
