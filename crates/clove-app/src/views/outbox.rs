//! The page of the mails that have not gone out.

use clove_core::{
    compose::{Failure, State},
    mail::{Account, Mailbox, SignIn},
};
use clove_store::LeavingMail;
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, base::TestSupportExt as _, div, px,
};
use jiff::{Timestamp, tz::TimeZone};

use super::Shell;
use crate::{
    components::{ActionButton, ButtonKind, OutboxRow, Scrolled, address_mark, notice, said},
    strings, theme,
};

/// The hour and minute of a time in seconds since 1970.
fn clock_time(seconds: i64) -> String {
    let Ok(at) = Timestamp::from_second(seconds) else {
        return String::new();
    };
    let at = at.to_zoned_datetime(TimeZone::system());
    format!("{:02}:{:02}", at.hour(), at.minute())
}

/// Why a mail did not go out. An address that signs in through the browser has no password
/// to check.
fn failed_words(why: Failure, sign_in: SignIn) -> strings::Text {
    match (why, sign_in) {
        (Failure::Login, SignIn::Microsoft) => strings::SEND_AFTER_SIGN_IN,
        _ => strings::failure(why),
    }
}

/// Where the mail stands, in words.
fn state_words(mail: &LeavingMail, sign_in: SignIn, now: i64) -> SharedString {
    match mail.state {
        State::Waiting { due, attempts: 0 } if due > now => {
            format!("{} {} s", strings::SENDS_IN, due - now).into()
        }
        State::Waiting { attempts: 0, .. } | State::Sending { .. } => strings::SENDING.into(),
        State::Waiting { due, .. } => {
            format!("{} {}", strings::TRIES_AGAIN, clock_time(due)).into()
        }
        State::Failed(why) => failed_words(why, sign_in).into(),
        State::Unknown if mail.settled => strings::UNKNOWN_ASK.into(),
        State::Unknown => strings::UNKNOWN_LOOKING.into(),
        State::Sent => strings::SENT.into(),
        State::Draft => SharedString::default(),
    }
}

fn row(mail: &LeavingMail, account: &Account, now: i64, cx: &mut Context<Shell>) -> AnyElement {
    let (id, draft) = (mail.id, &mail.draft);
    let number = u64::try_from(id.0).unwrap_or_default();
    let all = draft.to.iter().chain(&draft.cc).chain(&draft.bcc);
    let names: Vec<_> = all.map(Mailbox::shown_as).collect();
    let subject = if draft.subject.trim().is_empty() {
        strings::NO_SUBJECT.into()
    } else {
        SharedString::from(draft.subject.clone())
    };
    let settings = &account.settings;
    let row = OutboxRow::new(
        ("outgoing", number),
        address_mark(settings.symbol, settings.color, cx),
        names.join(", "),
        subject,
        state_words(mail, settings.sign_in, now),
    )
    .bad(matches!(mail.state, State::Failed(_) | State::Unknown));
    // While it is being handed over there is nothing to take back.
    let again = match mail.state {
        State::Waiting { .. } => strings::SEND_NOW,
        State::Failed(_) | State::Unknown => strings::AGAIN,
        _ => return row.into_any_element(),
    };
    let again = ActionButton::new(("send-again", number), again, ButtonKind::Secondary)
        .small()
        .on_click(cx.listener(move |this: &mut Shell, _, window, cx| {
            this.send_again(id, window, cx);
        }));
    let edit = ActionButton::new(
        ("edit-mail", number),
        strings::EDIT_MAIL,
        ButtonKind::Secondary,
    )
    .small()
    .on_click(cx.listener(move |this: &mut Shell, _, window, cx| {
        this.take_back(id, window, cx);
    }));
    row.action(again).action(edit).into_any_element()
}

/// The page of `mails`, which is `None` if they cannot be read.
pub(super) fn outbox_page(
    mails: Option<Vec<&LeavingMail>>,
    accounts: &[Account],
    now: i64,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let content = match mails {
        None => notice(strings::OUTBOX_UNREADABLE, true, None, cx),
        Some(mails) if mails.is_empty() => notice(strings::OUTBOX_EMPTY, false, None, cx),
        Some(mails) => {
            let rows: Vec<_> = mails
                .into_iter()
                .filter_map(|mail| {
                    let account = accounts.iter().find(|a| a.id == mail.draft.account)?;
                    Some(row(mail, account, now, cx))
                })
                .collect();
            let rows = div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .px(px(12.))
                .children(rows);
            Scrolled::column("outbox-scroll", rows)
                .flex_1()
                .min_h_0()
                .into_any_element()
        }
    };
    let theme = theme::current(cx);
    div()
        .id("outbox-page")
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
            said(strings::OUTBOX.get())
                .px(px(18.))
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD),
        )
        .child(content)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_microsoft_login_asks_for_a_new_one_and_no_password() {
        let microsoft = failed_words(Failure::Login, SignIn::Microsoft);
        let password = failed_words(Failure::Login, SignIn::Password);

        assert_eq!(microsoft, strings::SEND_AFTER_SIGN_IN);
        assert_eq!(password, strings::failure(Failure::Login));
    }
}
