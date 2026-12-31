//! The words of one message. Sender and subject come from strangers and are cleaned.

use clove_core::{notify::Notifications, shown_line};
use clove_store::Fresh;
use gpui_kit::{SharedString, SystemNotification, SystemNotificationAction};

use crate::strings;

/// The id of the button that marks as read.
pub(super) const READ: &str = "read";
/// The id of the button that archives.
pub(super) const ARCHIVE: &str = "archive";

fn cleaned(text: &str) -> SharedString {
    shown_line(text).into_owned().into()
}

fn button(id: &'static str, label: strings::Text) -> SystemNotificationAction {
    SystemNotificationAction {
        id: id.into(),
        label: label.get().into(),
    }
}

/// The message about one mail. Its tag is the mail's number here, which says nothing.
pub(super) fn one(mail: &Fresh, chosen: &Notifications) -> SystemNotification {
    let (title, body) = if chosen.hide_content {
        let title = if mail.important {
            strings::NEW_IMPORTANT_MAIL
        } else {
            strings::NEW_MAIL_TOLD
        };
        (title.get().into(), cleaned(&mail.address))
    } else {
        let name = mail.from.name();
        let sender = if name.is_empty() {
            mail.from.address()
        } else {
            name
        };
        let subject = if mail.subject.is_empty() {
            strings::NO_SUBJECT.get()
        } else {
            &mail.subject
        };
        (cleaned(sender), cleaned(subject))
    };
    SystemNotification {
        tag: format!("mail-{}", mail.key.0).into(),
        title,
        body,
        actions: vec![
            button(READ, strings::TOLD_READ),
            button(ARCHIVE, strings::ARCHIVE),
        ],
    }
}

/// The message about many mails at once. It has no buttons: a click shows the start page.
pub(super) fn many(tag: String, count: usize, important: usize) -> SystemNotification {
    let all_important = important == count;
    let kind = if all_important {
        strings::NEW_IMPORTANT_MAILS
    } else {
        strings::NEW_MAILS_TOLD
    };
    let body = if all_important || important == 0 {
        String::new()
    } else {
        format!("{important} {}", strings::OF_THEM_IMPORTANT.get())
    };
    SystemNotification {
        tag: tag.into(),
        title: format!("{count} {}", kind.get()).into(),
        body: body.into(),
        actions: Vec::new(),
    }
}
