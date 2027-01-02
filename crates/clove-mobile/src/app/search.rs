//! The search: what was found above, the field in reach of the thumb.

use clove_ui::{
    components::phone::{PhoneMailRow, Tap, day_heading, search_bar, sp},
    strings, theme,
};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use super::{Phone, frame::Room, mails::part};
use crate::nav::Page;

impl Phone {
    fn results(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let found = self.listed();
        if self.nav.query.trim().is_empty() || self.shelf.of != Some(Page::Search) {
            return Vec::new();
        }
        if found.is_empty() {
            let muted = theme::current(cx).colors.muted;
            return vec![
                div()
                    .px(px(18.))
                    .py(px(16.))
                    .text_size(sp(15.))
                    .text_color(muted)
                    .child(strings::NOTHING_FOUND.get())
                    .into_any_element(),
            ];
        }
        let word = if found.len() == 1 {
            strings::PHONE_ONE_MAIL
        } else {
            strings::PHONE_MAILS
        };
        let count = format!("{} {}", found.len(), word.get());
        let mut lines = vec![day_heading(count, cx)];
        for mail in found {
            let key = mail.key.0;
            let open: Tap = Self::go(cx, move |nav| nav.open(Page::Reader(key)));
            let mut row = self.row_of(mail, true, cx);
            row.unread = false;
            let press = open.clone();
            let id = ("found", part(key));
            lines.push(PhoneMailRow::new(id, row, open, press).into_any_element());
        }
        lines
    }

    pub(super) fn search_page(
        &self,
        room: Room,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let close = Self::tap(cx, |this, window, cx| {
            // The button leaves the page, also while the keyboard is up.
            let before = this.nav.page().clone();
            this.nav.back(false);
            this.arrive(&before, window, cx);
        });
        let bar = search_bar(
            &self.field,
            strings::SEARCH.get().into(),
            strings::PHONE_CLOSE_SEARCH.get().into(),
            close,
            cx,
        );
        div()
            .size_full()
            .pt(room.top + px(8.))
            .pb(room.low + px(8.))
            .flex()
            .flex_col()
            .child(
                div()
                    .id("results")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .children(self.results(cx)),
            )
            .child(div().px(px(14.)).pt(px(8.)).child(bar))
            .into_any_element()
    }
}
