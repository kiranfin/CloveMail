//! The column beside the page: the new mails that can wait, counted by kind, and the own
//! mails that wait for an answer.

use clove_core::{kinds::Kind, mail::FolderRole};
use clove_store::{Awaited, KindWaiting, Today};
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, base::TestSupportExt as _, div, px,
};

use super::{Asked, StartPage, draw::local, words};
use crate::{
    components::{AwaitedRow, NavEntry, Scrolled, icon, said},
    strings, theme,
    views::inbox::FolderPlace,
};

/// Width of the column.
const WIDTH: f32 = 232.;

/// The name of a kind.
pub(crate) const fn kind_name(kind: Kind) -> strings::Text {
    match kind {
        Kind::Collaboration => strings::KIND_COLLABORATION,
        Kind::Personal => strings::KIND_PERSONAL,
        Kind::Orders => strings::KIND_ORDERS,
        Kind::Newsletters => strings::KIND_NEWSLETTERS,
        Kind::Other => strings::KIND_OTHER,
    }
}

/// The sign of a kind.
pub(crate) const fn kind_glyph(kind: Kind) -> &'static str {
    match kind {
        Kind::Collaboration => "people",
        Kind::Personal => "heart",
        Kind::Orders => "bag",
        Kind::Newsletters => "book",
        Kind::Other => "more",
    }
}

fn entry(group: &KindWaiting, cx: &mut Context<StartPage>) -> NavEntry {
    let (kind, mails) = (group.kind, group.mails.clone());
    let text = theme::current(cx).colors.text;
    let number = u64::from(kind as u8);
    let show = cx.listener(move |_, _, _, cx| StartPage::show_waiting(kind, &mails, cx));
    NavEntry::new(
        ("waiting", number),
        icon(kind_glyph(kind), text),
        kind_name(kind).get(),
        show,
    )
    .count(group.mails.len())
}

fn awaited(one: &Awaited, now: i64, cx: &mut Context<StartPage>) -> AwaitedRow {
    let number = u64::try_from(one.key.0).unwrap_or_default();
    let subject = match one.subject.as_str() {
        "" => strings::NO_SUBJECT.get(),
        subject => subject,
    };
    let since = words::waiting_since(local(one.sent).date(), local(now).date());
    let detail = match &one.to {
        Some(to) => format!("{}, {since}", to.shown_as()),
        None => since,
    };
    let folder = FolderPlace {
        account: one.account,
        id: one.folder,
        role: Some(FolderRole::Sent),
        name: String::new(),
    };
    let key = one.key;
    let open = cx.listener(move |_, _, _, cx| cx.emit(Asked::Sent(folder.clone(), key)));
    AwaitedRow::new(("awaited", number), subject, detail, open)
}

fn heading(text: strings::Text) -> impl gpui_kit::IntoElement {
    said(text.get())
        .flex_shrink_0()
        .px(px(9.))
        .py(px(7.))
        .font_weight(FontWeight::SEMIBOLD)
}

impl StartPage {
    /// `None` while nothing else is new and no answer is waited for.
    pub(super) fn side(&self, today: &Today, cx: &mut Context<Self>) -> Option<AnyElement> {
        if today.waiting.is_empty() && today.awaited.is_empty() {
            return None;
        }
        let entries: Vec<_> = today.waiting.iter().map(|group| entry(group, cx)).collect();
        let can_wait = (!entries.is_empty()).then(|| {
            div()
                .id("can-wait")
                .test_support()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(heading(strings::CAN_WAIT))
                .children(entries)
        });
        let now = self.clock.now(cx);
        let rows: Vec<_> = today
            .awaited
            .iter()
            .map(|one| awaited(one, now, cx))
            .collect();
        let you_wait = (!rows.is_empty()).then(|| {
            div()
                .id("you-wait")
                .test_support()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(heading(strings::YOU_WAIT))
                .children(rows)
        });
        let both = div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .children(can_wait)
            .children(you_wait);
        let theme = theme::current(cx);
        let column = div()
            .w(px(WIDTH))
            .flex_shrink_0()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .p(px(9.))
            .rounded(px(theme.radii.panel))
            .bg(theme.colors.panel)
            .child(Scrolled::column("start-side", both).min_h_0());
        Some(column.into_any_element())
    }
}
