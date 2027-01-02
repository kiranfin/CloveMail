//! The inbox and a folder: a title, the addresses, how the fetching stands and the mails by
//! day.

use std::time::Duration;

use clove_core::mail::{AccountId, FolderRole};
use clove_sync::{SyncError, SyncState};
use clove_ui::{
    components::phone::{
        Chip, PhoneMailRow, PullToFetch, SwipeRow, SwipeSide, chip_strip, day_heading,
        fetching_line, round_button, sp, wide_button,
    },
    strings, theme,
};
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, base::TestSupportExt as _,
    div, list, px,
};

use super::{
    Phone,
    frame::{Room, sky, sky_end},
    mails::{number, part},
    rows::Row,
};
use crate::nav::{Page, Sheet};

/// A fetch is shown at least this long, so that it is seen to happen.
const FETCH_SHOWN: Duration = Duration::from_millis(800);

impl Phone {
    /// Looks for new mails of every address now.
    pub(super) fn fetch(&mut self, cx: &mut Context<Self>) {
        if self.fetching {
            return;
        }
        self.fetching = true;
        let mut answers = Vec::new();
        let ids: Vec<AccountId> = self.book.accounts().iter().map(|a| a.id).collect();
        for id in ids {
            let stopped = matches!(self.book.state(id), Some(SyncState::Failed(_)));
            let folders = self.shelf.folders.get(&id);
            let inbox = folders.and_then(|folders| {
                folders
                    .iter()
                    .find(|folder| folder.role == Some(FolderRole::Inbox))
            });
            match inbox {
                Some(inbox) if !stopped => {
                    answers.push(self.book.servers().check_folder(id, inbox.id));
                }
                _ => self.book.watch_again(id),
            }
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(FETCH_SHOWN).await;
            for answer in answers {
                // How it went shows in the state of the address.
                let _ = answer.await;
            }
            let _ = this.update(cx, |this, cx| {
                this.fetching = false;
                this.refresh(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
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
                ),
                round_button("more", "more", strings::PHONE_MORE, 44., true, more, cx),
            )
        } else {
            let done = Self::go(cx, |nav| nav.picked.clear());
            let all = Self::tap(cx, |this, _, cx| {
                this.nav.picked = this.listed().iter().map(|mail| mail.key.0).collect();
                this.changed(cx);
            });
            let label = strings::PHONE_DONE_PICKING;
            (
                round_button("done", "close", label, 44., true, done, cx),
                wide_button("pick-all", None, strings::PHONE_ALL, false, all, cx),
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

    fn chips(
        &self,
        current: Option<i64>,
        counts: &[(i64, usize)],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let everyone = (None, self.unread(None));
        let each = counts.iter().map(|&(id, count)| (Some(id), count));
        let chips = std::iter::once(everyone)
            .chain(each)
            .map(|(address, count)| {
                let account = address.and_then(|id| self.account(AccountId(id)));
                Chip {
                    label: account.map_or_else(
                        || strings::PHONE_ALL.into(),
                        |a| a.settings.name.clone().into(),
                    ),
                    mark: account
                        .and_then(|a| self.mark(a.id, cx))
                        .map(|(c, g)| (g, c)),
                    count: number(count),
                    current: current == address,
                    on_tap: Self::go(cx, move |nav| nav.switch_to(Page::Inbox(address))),
                }
            })
            .collect();
        chip_strip(chips, cx).into_any_element()
    }

    fn mail_row(&self, at: usize, ticked: Option<bool>, cx: &mut Context<Self>) -> AnyElement {
        let Some(mail) = self.listed().get(at) else {
            return div().into_any_element();
        };
        let key = mail.key.0;
        let marked = matches!(self.nav.page(), Page::Inbox(None));
        let tap = if ticked.is_some() {
            Self::go(cx, move |nav| nav.pick(key))
        } else {
            Self::go(cx, move |nav| nav.open(Page::Reader(key)))
        };
        let press = Self::go(cx, move |nav| nav.pick(key));
        let id = ("mail", part(key));
        let row = PhoneMailRow::new(id, self.row_of(mail, marked, cx), tap, press).ticked(ticked);
        let side = |glyph, label: strings::Text, danger| SwipeSide {
            glyph,
            label: label.into(),
            danger,
            run: Self::not_yet(cx),
        };
        SwipeRow::new(
            ("swipe", part(key)),
            row,
            side("archive", strings::ARCHIVE, false),
            side("trash", strings::DELETE, true),
        )
        .into_any_element()
    }

    /// A line about an address, which leads to its password if only that helps.
    fn status_row(&self, id: i64, words: SharedString, cx: &mut Context<Self>) -> AnyElement {
        let state = self.book.state(AccountId(id));
        let password = matches!(
            state,
            Some(SyncState::Failed(error)) if needs_password(error)
        );
        let run = Self::tap(cx, move |this, window, cx| {
            if password {
                this.change_password(AccountId(id), window, cx);
            }
        });
        let c = theme::current(cx).colors.clone();
        div()
            .id(("status", part(id)))
            .test_support()
            .on_click(move |_, window, cx| run(window, cx))
            .mx(px(14.))
            .mt(px(10.))
            .px(px(14.))
            .py(px(10.))
            .rounded(px(18.))
            .bg(c.selection)
            .text_size(sp(14.))
            .child(words)
            .into_any_element()
    }

    fn draw_row(&mut self, at: usize, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        match self.rows.get(at).cloned() {
            Some(Row::Title(words)) => div()
                .px(px(18.))
                .pt(px(12.))
                .text_size(sp(30.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(words)
                .into_any_element(),
            Some(Row::Chips(current, counts)) => self.chips(current, &counts, cx),
            Some(Row::Fetching) => fetching_line(strings::PHONE_FETCHING, cx),
            Some(Row::Status(id, words)) => self.status_row(id, words, cx),
            Some(Row::Day(day)) => day_heading(day.heading(strings::language()), cx),
            Some(Row::Mail { at, ticked, .. }) => self.mail_row(at, ticked, cx),
            Some(Row::Quiet(words)) => div()
                .px(px(18.))
                .py(px(24.))
                .text_color(muted)
                .child(words)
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

/// Whether only the password of the address can bring its mails again.
fn needs_password(error: SyncError) -> bool {
    use clove_sync::ConnectError;
    matches!(
        error,
        SyncError::NoPassword | SyncError::Connect(ConnectError::Rejected)
    )
}

/// The role of a folder that a tile of the side panel stands for.
pub(super) const TILES: [FolderRole; 6] = [
    FolderRole::Inbox,
    FolderRole::Drafts,
    FolderRole::Sent,
    FolderRole::Archive,
    FolderRole::Spam,
    FolderRole::Trash,
];
