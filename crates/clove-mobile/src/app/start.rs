//! The start page: the landscape with the greeting, and what is new.

use clove_flow::words::{greeting, today_in_words};
use clove_ui::{
    components::phone::{round_button, sp, wide_button},
    strings, theme,
};
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Rgba, SharedString, StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _,
    div, px,
};
use jiff::ZonedDateTime;

use super::{
    Phone,
    frame::{Room, sky},
};
use crate::nav::{Page, Sheet};

impl Phone {
    fn hello() -> AnyElement {
        let now = ZonedDateTime::now();
        div()
            .pt(px(10.))
            .pb(px(96.))
            .px(px(18.))
            .child(
                div()
                    .text_size(sp(34.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(greeting(&now).get()),
            )
            .child(
                div()
                    .text_size(sp(15.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(today_in_words(&now)),
            )
            .into_any_element()
    }

    /// What there is to say, and where to go from there.
    fn news(&self, cx: &mut Context<Self>) -> AnyElement {
        let unread = self.unread(None);
        let (title, detail, button): (SharedString, Option<SharedString>, _) =
            if self.book.broken().is_some() {
                (strings::DATABASE_UNREADABLE.get().into(), None, None)
            } else if self.book.accounts().is_empty() {
                let add = wide_button(
                    "first-address",
                    Some("plus"),
                    strings::ADD_ADDRESS_HINT,
                    true,
                    Self::add_address(cx),
                    cx,
                );
                let detail = strings::PHONE_NO_ADDRESS_DETAIL.get().into();
                (
                    strings::PHONE_NO_ADDRESS.get().into(),
                    Some(detail),
                    Some(add),
                )
            } else {
                let title = match unread {
                    0 => strings::PHONE_ALL_READ.get().into(),
                    1 => strings::PHONE_UNREAD_ONE.get().into(),
                    count => format!("{count} {}", strings::PHONE_UNREAD_MANY.get()).into(),
                };
                let inbox = wide_button(
                    "to-inbox",
                    Some("inbox"),
                    strings::PHONE_TO_INBOX,
                    false,
                    Self::go(cx, |nav| nav.switch_to(Page::Inbox(None))),
                    cx,
                );
                (title, None, Some(inbox))
            };
        let c = theme::current(cx).colors.clone();
        div()
            .mx(px(14.))
            .px(px(16.))
            .py(px(16.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .rounded(px(22.))
            .bg(c.selection)
            .child(
                div()
                    .text_size(sp(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
            .children(detail.map(|detail| div().text_size(sp(15.)).child(detail)))
            .children(button)
            .into_any_element()
    }

    fn start_head(room: Room, cx: &mut Context<Self>) -> AnyElement {
        let side = Self::go(cx, |nav| nav.side = true);
        let looks = Self::go(cx, |nav| nav.sheet = Some(Sheet::Looks));
        let bar = div()
            .pt(room.top + px(4.))
            .px(px(14.))
            .flex()
            .items_center()
            .justify_between()
            .child(round_button(
                "open-side",
                "panel",
                strings::OPEN_SIDE,
                44.,
                true,
                side,
                cx,
            ))
            .child(round_button(
                "looks",
                "look",
                strings::PHONE_LOOKS,
                44.,
                true,
                looks,
                cx,
            ));
        // The tint of the sky behind the landscape.
        let tint = Rgba {
            a: 0.12,
            ..theme::current(cx).colors.primary
        };
        div()
            .relative()
            .bg(tint)
            .children(sky(36., 1., cx))
            .child(div().relative().child(bar).child(Self::hello()))
            .into_any_element()
    }

    pub(super) fn start_page(&self, room: Room, cx: &mut Context<Self>) -> AnyElement {
        let panel = theme::current(cx).colors.panel;
        let sheet = div()
            .mt(px(-28.))
            .relative()
            .pt(px(18.))
            .pb(px(110.) + room.low)
            .rounded_t(px(28.))
            .bg(panel)
            .child(self.news(cx));
        div()
            .id("start")
            .test_support()
            .size_full()
            .overflow_y_scroll()
            .bg(panel)
            .child(Self::start_head(room, cx))
            .child(sheet)
            .into_any_element()
    }
}
