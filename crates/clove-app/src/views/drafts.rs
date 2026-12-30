//! The list of the drafts: those written here, then those only the server has.

use clove_core::mail::{Account, AccountId, Mailbox};
use clove_store::{ListedDraft, SavedDraft};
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
        open,
    )
    .action(discard)
    .into_any_element()
}

/// A draft that only the server has yet.
fn server_row(
    listed: &ListedDraft,
    account: &Account,
    now: &ZonedDateTime,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let number = u64::try_from(listed.key.0).unwrap_or_default();
    let names: Vec<_> = listed.to.iter().map(Mailbox::shown_as).collect();
    let settings = &account.settings;
    let taken = listed.clone();
    let open = cx.listener(move |this: &mut Shell, _, window, cx| {
        this.open_server_draft(taken.clone(), window, cx);
    });
    DraftRow::new(
        ("server-draft", number),
        address_mark(settings.symbol, settings.color, cx),
        or(&names.join(", "), strings::NO_RECIPIENT),
        or(&listed.subject, strings::NO_SUBJECT),
        date_label(listed.changed, now),
        open,
    )
    .into_any_element()
}

/// The page of `drafts`, which is `None` if they cannot be read, and of those only the
/// server has.
pub(super) fn drafts_page(
    drafts: Option<&[SavedDraft]>,
    elsewhere: &[ListedDraft],
    accounts: &[Account],
    only: Option<AccountId>,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let wanted = |account: AccountId| only.is_none_or(|only| only == account);
    let drafts: Option<Vec<&SavedDraft>> = drafts.map(|drafts| {
        let drafts = drafts.iter();
        drafts.filter(|saved| wanted(saved.draft.account)).collect()
    });
    let elsewhere: Vec<&ListedDraft> = elsewhere.iter().filter(|d| wanted(d.account)).collect();
    let content = match drafts.as_deref() {
        None => notice(strings::DRAFTS_UNREADABLE, true, None, cx),
        Some([]) if elsewhere.is_empty() => notice(strings::NO_DRAFTS, false, None, cx),
        Some(drafts) => {
            let now = ZonedDateTime::now();
            let mut rows: Vec<_> = drafts
                .iter()
                .filter_map(|&saved| {
                    let account = accounts.iter().find(|a| a.id == saved.draft.account)?;
                    Some(row(saved, account, &now, cx))
                })
                .collect();
            rows.extend(elsewhere.iter().filter_map(|listed| {
                let account = accounts.iter().find(|a| a.id == listed.account)?;
                Some(server_row(listed, account, &now, cx))
            }));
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
