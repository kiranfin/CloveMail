//! The list of the drafts that are not open anywhere else than here.

use clove_core::mail::{Account, Mailbox};
use clove_store::SavedDraft;
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, base::TestSupportExt as _, div, px,
};
use jiff::ZonedDateTime;

use super::{Shell, inbox::date_label};
use crate::{
    components::{DraftRow, IconButton, Scrolled, address_mark, notice, said},
    strings, theme,
};

fn or(words: &str, none: strings::Text) -> SharedString {
    if words.trim().is_empty() {
        none.into()
    } else {
        words.to_owned().into()
    }
}

fn row(
    saved: &SavedDraft,
    account: &Account,
    now: &ZonedDateTime,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let (id, draft) = (saved.id, &saved.draft);
    let number = u64::try_from(id.0).unwrap_or_default();
    let names: Vec<_> = draft.to.iter().map(Mailbox::shown_as).collect();
    let settings = &account.settings;
    let shell = cx.entity().downgrade();
    let discard = IconButton::new(
        ("discard-draft", number),
        "trash",
        strings::DISCARD,
        move |_, window, cx| {
            // The window is closing if the shell is gone.
            let _ = shell.update(cx, |this, cx| this.ask_discard(id, window, cx));
        },
    );
    let open = cx.listener(move |this: &mut Shell, _, window, cx| this.open_draft(id, window, cx));
    DraftRow::new(
        ("draft", number),
        address_mark(settings.symbol, settings.color, cx),
        or(&names.join(", "), strings::NO_RECIPIENT),
        or(&draft.subject, strings::NO_SUBJECT),
        date_label(saved.changed, now),
        discard,
        open,
    )
    .into_any_element()
}

/// The page of `drafts`, which is `None` if they cannot be read.
pub(super) fn drafts_page(
    drafts: Option<&[SavedDraft]>,
    accounts: &[Account],
    cx: &mut Context<Shell>,
) -> AnyElement {
    let content = match drafts {
        None => notice(strings::DRAFTS_UNREADABLE, true, None, cx),
        Some([]) => notice(strings::NO_DRAFTS, false, None, cx),
        Some(drafts) => {
            let now = ZonedDateTime::now();
            let rows: Vec<_> = drafts
                .iter()
                .filter_map(|saved| {
                    let account = accounts.iter().find(|a| a.id == saved.draft.account)?;
                    Some(row(saved, account, &now, cx))
                })
                .collect();
            let rows = div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .px(px(8.))
                .children(rows);
            Scrolled::column("drafts-scroll", rows)
                .flex_1()
                .min_h_0()
                .into_any_element()
        }
    };
    let theme = theme::current(cx);
    div()
        .id("drafts-page")
        .test_support()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(8.))
        .py(px(12.))
        .rounded(px(theme.radii.panel))
        .bg(theme.colors.panel)
        .child(
            said(strings::DRAFTS.get())
                .px(px(18.))
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD),
        )
        .child(content)
        .into_any_element()
}
