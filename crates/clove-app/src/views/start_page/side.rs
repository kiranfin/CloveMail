//! The column beside the page: the new mails that can wait, counted by kind.

use clove_core::kinds::Kind;
use clove_store::{KindWaiting, Today};
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, base::TestSupportExt as _, div, px,
};

use super::StartPage;
use crate::{
    components::{NavEntry, icon, said},
    strings, theme,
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

impl StartPage {
    /// `None` while nothing else is new.
    pub(super) fn side(today: &Today, cx: &mut Context<Self>) -> Option<AnyElement> {
        if today.waiting.is_empty() {
            return None;
        }
        let entries: Vec<_> = today.waiting.iter().map(|group| entry(group, cx)).collect();
        let theme = theme::current(cx);
        let column = div()
            .id("can-wait")
            .test_support()
            .w(px(WIDTH))
            .flex_shrink_0()
            .min_h_0()
            .overflow_hidden()
            .flex()
            .flex_col()
            .gap(px(2.))
            .p(px(9.))
            .rounded(px(theme.radii.panel))
            .bg(theme.colors.panel)
            .child(
                said(strings::CAN_WAIT.get())
                    .px(px(9.))
                    .py(px(7.))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .children(entries);
        Some(column.into_any_element())
    }
}
