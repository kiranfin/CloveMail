//! The inbox and a folder: a title, the addresses and the mails by day.

use clove_ui::{
    components::phone::{
        Chip, PhoneMailRow, PullToFetch, SwipeRow, SwipeSide, chip_strip, day_heading,
        fetching_line, round_button, sp, wide_button,
    },
    strings, theme,
};
use gpui_kit::{
    AnyElement, Context, FontWeight, IntoElement as _, ParentElement as _, Styled as _, Window,
    div, list, px,
};

use super::{
    Phone,
    frame::{Room, sky, sky_end},
    mails::{Change, color, number, row_of},
};
use crate::{
    nav::{Page, Sheet},
    sample::{ADDRESSES, Day},
};

/// One line of the list. Equal rows are drawn alike, so that only changed ones are measured
/// again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Row {
    Title(String),
    Chips(Option<usize>, [usize; 4]),
    Fetching,
    Day(Day),
    Mail {
        id: u32,
        unread: bool,
        ticked: Option<bool>,
    },
    Empty,
    /// Room below the last mail, so that it can be pulled above the dock.
    End,
}

impl Phone {
    fn title(&self) -> String {
        if !self.nav.picked.is_empty() {
            return format!("{} {}", self.nav.picked.len(), strings::PHONE_PICKED.get());
        }
        match self.nav.page() {
            Page::Folder(name) => name.clone(),
            _ => strings::INBOX.get().to_owned(),
        }
    }

    fn rows_now(&self) -> Vec<Row> {
        let picking = !self.nav.picked.is_empty();
        let mut rows = vec![Row::Title(self.title())];
        if let Page::Inbox(address) = self.nav.page()
            && !picking
        {
            let counts = [None, Some(0), Some(1), Some(2)].map(|a| self.unread(a));
            rows.push(Row::Chips(*address, counts));
        }
        if self.fetching {
            rows.push(Row::Fetching);
        }
        let mut day = None;
        for mail in self.listed() {
            if day != Some(mail.day) {
                day = Some(mail.day);
                rows.push(Row::Day(mail.day));
            }
            rows.push(Row::Mail {
                id: mail.id,
                unread: mail.unread,
                ticked: picking.then(|| self.nav.picked.contains(&mail.id)),
            });
        }
        if day.is_none() {
            rows.push(Row::Empty);
        }
        rows.push(Row::End);
        rows
    }

    /// Tells the list which rows changed, and only those, so that it stays where it is.
    fn take_rows(&mut self, rows: Vec<Row>) {
        let old = &self.rows;
        let same_start = old.iter().zip(&rows).take_while(|(a, b)| a == b).count();
        let left = old.len().min(rows.len()) - same_start;
        let same_end = old
            .iter()
            .rev()
            .zip(rows.iter().rev())
            .take(left)
            .take_while(|(a, b)| a == b)
            .count();
        if same_start != rows.len() || old.len() != rows.len() {
            let changed = same_start..old.len() - same_end;
            self.list
                .splice(changed, rows.len() - same_start - same_end);
        }
        self.rows = rows;
    }

    fn top_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let (left, right) = if self.nav.picked.is_empty() {
            let side = Self::go(cx, |nav| nav.side = true);
            let more = Self::go(cx, |nav| nav.sheet = Some(Sheet::More));
            (
                round_button(
                    "open-side",
                    "panel",
                    strings::OPEN_SIDE,
                    44.,
                    true,
                    side,
                    cx,
                )
                .into_any_element(),
                round_button("more", "more", strings::PHONE_MORE, 44., true, more, cx)
                    .into_any_element(),
            )
        } else {
            let done = Self::go(cx, |nav| nav.picked.clear());
            let all = Self::tap(cx, |this, _, cx| {
                this.nav.picked = this.listed().iter().map(|mail| mail.id).collect();
                this.changed(cx);
            });
            (
                round_button(
                    "done",
                    "close",
                    strings::PHONE_DONE_PICKING,
                    44.,
                    true,
                    done,
                    cx,
                )
                .into_any_element(),
                wide_button("pick-all", None, strings::PHONE_ALL, false, all, cx)
                    .into_any_element(),
            )
        };
        div()
            .h(px(48.))
            .px(px(14.))
            .flex()
            .items_center()
            .justify_between()
            .child(left)
            .child(right)
            .into_any_element()
    }

    fn chips(current: Option<usize>, counts: [usize; 4], cx: &mut Context<Self>) -> AnyElement {
        let entries = std::iter::once(None).chain((0..ADDRESSES.len()).map(Some));
        let chips = entries
            .zip(counts)
            .map(|(address, count)| Chip {
                label: address
                    .map_or_else(|| strings::PHONE_ALL.into(), |a| ADDRESSES[a].name.into()),
                mark: address.map(|a| (ADDRESSES[a].glyph, color(a, cx))),
                count: number(count),
                current: current == address,
                on_tap: Self::go(cx, move |nav| nav.switch_to(Page::Inbox(address))),
            })
            .collect();
        chip_strip(chips, cx).into_any_element()
    }

    fn mail_row(&self, id: u32, ticked: Option<bool>, cx: &mut Context<Self>) -> AnyElement {
        let Some(mail) = self.mails.iter().find(|mail| mail.id == id) else {
            return div().into_any_element();
        };
        let marked = matches!(self.nav.page(), Page::Inbox(None));
        let tap = if ticked.is_some() {
            Self::go(cx, move |nav| nav.pick(id))
        } else {
            Self::go(cx, move |nav| nav.open(Page::Reader(id)))
        };
        let press = Self::go(cx, move |nav| nav.pick(id));
        let row = PhoneMailRow::new(("mail", id as usize), row_of(mail, marked, cx), tap, press)
            .ticked(ticked);
        let side = |glyph, label: strings::Text, change| SwipeSide {
            glyph,
            label: label.into(),
            danger: change == Change::Trash,
            run: Self::tap(cx, move |this, _, cx| this.change(&[id], change, cx)),
        };
        SwipeRow::new(
            ("swipe", id as usize),
            row,
            side("archive", strings::ARCHIVE, Change::Archive),
            side("trash", strings::DELETE, Change::Trash),
        )
        .into_any_element()
    }

    fn draw_row(&mut self, at: usize, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        match self.rows.get(at).cloned() {
            Some(Row::Title(words)) => div()
                .px(px(18.))
                .pt(px(12.))
                .text_size(sp(30.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(words)
                .into_any_element(),
            Some(Row::Chips(current, counts)) => Self::chips(current, counts, cx),
            Some(Row::Fetching) => fetching_line(strings::PHONE_FETCHING, cx),
            Some(Row::Day(day)) => day_heading(day.heading().get(), cx),
            Some(Row::Mail { id, ticked, .. }) => self.mail_row(id, ticked, cx),
            Some(Row::Empty) => div()
                .px(px(18.))
                .py(px(24.))
                .text_color(theme::current(cx).colors.muted)
                .child(strings::PHONE_EMPTY.get())
                .into_any_element(),
            Some(Row::End) | None => div().h(px(110.)).into_any_element(),
        }
    }

    pub(super) fn list_page(&mut self, room: Room, cx: &mut Context<Self>) -> AnyElement {
        let rows = self.rows_now();
        self.take_rows(rows);
        let drawn = list(self.list.clone(), cx.processor(Self::draw_row)).size_full();
        let fetch = Self::tap(cx, |this, _, cx| this.fetch(cx));
        let pulled = PullToFetch::new("pull", self.list.clone(), drawn, fetch);
        let head = div()
            .relative()
            .pt(room.top + px(4.))
            .child(self.top_bar(cx));
        div()
            .relative()
            .size_full()
            .children(sky(0., 0.5, cx))
            .child(sky_end(cx))
            .flex()
            .flex_col()
            .child(head)
            .child(div().relative().flex_1().min_h_0().child(pulled))
            .into_any_element()
    }
}
