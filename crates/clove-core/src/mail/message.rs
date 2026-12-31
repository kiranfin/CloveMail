//! A mail as it is listed and kept, and what can be done with it.

use std::{cmp::Ordering, fmt};

use serde::{Deserialize, Serialize};

use super::{AccountId, Checks, Mailbox};

/// Which folder of which account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FolderId(pub i64);

/// Which mail in the local store. The server's own number can change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MessageKey(pub i64);

/// What a folder is for. An account has at most one of each, its own folders have none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FolderRole {
    /// Where mails arrive.
    Inbox,
    /// Deleted mails.
    Trash,
    /// Mails put away.
    Archive,
    /// Mails that were sent.
    Sent,
    /// Mails that are still being written.
    Drafts,
    /// Mails nobody wants.
    Spam,
}

/// What the server remembers about a mail.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Flags {
    /// It was read.
    pub seen: bool,
    /// It was starred.
    pub flagged: bool,
    /// It was replied to.
    pub answered: bool,
}

/// What the user does with a mail. Deleting only ever moves to the trash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Mark as read or as unread.
    SetSeen(bool),
    /// Mark with a star.
    Star,
    /// Move to the archive.
    Archive,
    /// Move to the trash.
    Trash,
    /// Move to the trash, to be deleted for good after so many days there. Only a rule
    /// does this; what waits for the server is a plain move to the trash.
    TrashFor(u16),
    /// Move to a folder of the same account.
    MoveTo(FolderId),
    /// Say whether it is important. Only known on this PC.
    SetImportant(bool),
}

impl Action {
    /// Whether the mail leaves its folder.
    #[must_use]
    pub const fn moves(self) -> bool {
        !matches!(self, Self::SetSeen(_) | Self::Star | Self::SetImportant(_))
    }

    /// The use of the folder it goes to, `None` where the folder itself is named.
    #[must_use]
    pub const fn role(self) -> Option<FolderRole> {
        match self {
            Self::SetSeen(_) | Self::Star | Self::MoveTo(_) | Self::SetImportant(_) => None,
            Self::Archive => Some(FolderRole::Archive),
            Self::Trash | Self::TrashFor(_) => Some(FolderRole::Trash),
        }
    }

    /// Whether `other` has nothing left to say after this one. Of two rules that disagree
    /// about the importance the first one holds.
    #[must_use]
    pub fn settles(self, other: Self) -> bool {
        matches!(
            (self, other),
            (Self::SetImportant(_), Self::SetImportant(_))
        ) || self == other
    }

    /// The flags after it.
    #[must_use]
    pub const fn flags_after(self, flags: Flags) -> Flags {
        match self {
            Self::SetSeen(seen) => Flags { seen, ..flags },
            Self::Star => Flags {
                flagged: true,
                ..flags
            },
            Self::Archive
            | Self::Trash
            | Self::TrashFor(_)
            | Self::MoveTo(_)
            | Self::SetImportant(_) => flags,
        }
    }
}

/// What a mail says about itself. Names and subject are cleaned before they get here.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Envelope {
    /// Its `Message-ID`, to group conversations later.
    pub message_id: Option<String>,
    /// The `Message-ID` it replies to.
    pub in_reply_to: Option<String>,
    /// The sender.
    pub from: Mailbox,
    /// Recipients.
    pub to: Vec<Mailbox>,
    /// Recipients of a copy.
    pub cc: Vec<Mailbox>,
    /// The subject, empty if there is none.
    pub subject: String,
    /// The mailing list it came through, as its `List-Id` names it.
    pub list: Option<String>,
    /// What the provider found when it checked the sender.
    pub checks: Checks,
    /// It offers to unsubscribe, as newsletters do without a mailing list.
    pub bulk: bool,
    /// The sender marked it as urgent.
    pub urgent: bool,
    /// When the server received it, in seconds since 1970. The date the sender writes can
    /// say anything.
    pub received: i64,
    /// Size on the server, in bytes.
    pub size: u32,
}

impl fmt::Debug for Envelope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Envelope")
            .field("received", &self.received)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

/// A file that came with a mail.
#[derive(Clone, PartialEq, Eq)]
pub struct Attachment {
    /// A safe file name.
    pub name: String,
    /// Its media type, such as `application/pdf`.
    pub media_type: String,
    /// Size in bytes.
    pub size: u64,
    /// Which part of the mail holds it.
    pub part: u32,
}

impl fmt::Debug for Attachment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Attachment")
            .field("size", &self.size)
            .field("part", &self.part)
            .finish_non_exhaustive()
    }
}

/// The content of a mail, as it was sent. HTML is untrusted input until it is parsed.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Body {
    /// The plain text part.
    pub text: Option<String>,
    /// The HTML part.
    pub html: Option<String>,
    /// The pictures the HTML shows from the mail itself.
    pub pictures: Vec<InlinePicture>,
    /// What an answer needs of the header. `None` for contents saved before 0.3.0, which
    /// are fetched again before they are answered.
    pub headers: Option<ReplyHeaders>,
}

/// What a mail says about where answers belong and which conversation it is part of.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct ReplyHeaders {
    /// Where the sender wants answers.
    pub reply_to: Vec<Mailbox>,
    /// The `Message-ID`s of the conversation before it, oldest first.
    pub references: Vec<String>,
    /// The address of the mailing list it came through.
    pub list: Option<String>,
}

/// A picture that came inside a mail.
#[derive(Clone, PartialEq, Eq)]
pub struct InlinePicture {
    /// Its `Content-ID`, by which the HTML names it.
    pub id: String,
    /// The file as it was sent, untrusted like everything of a mail.
    pub data: Vec<u8>,
}

impl fmt::Debug for InlinePicture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "InlinePicture({} bytes)", self.data.len())
    }
}

impl fmt::Debug for Body {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Body(..)")
    }
}

/// A mail of the local store.
#[derive(Clone, PartialEq, Eq)]
pub struct Message {
    /// Which one.
    pub key: MessageKey,
    /// Of which address.
    pub account: AccountId,
    /// In which folder.
    pub folder: FolderId,
    /// The server's number for it in that folder.
    pub uid: u32,
    /// What it says about itself.
    pub envelope: Envelope,
    /// What happened to it.
    pub flags: Flags,
    /// Its first words.
    pub preview: String,
    /// Whether files came with it.
    pub has_attachments: bool,
}

impl fmt::Debug for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Message")
            .field("key", &self.key)
            .field("account", &self.account)
            .field("uid", &self.uid)
            .finish_non_exhaustive()
    }
}

/// The order of the bundled inbox: the newest first, whatever the address. Mails of the same
/// second keep a fixed order, so that the list does not jump.
#[must_use]
pub fn inbox_order(a: &Message, b: &Message) -> Ordering {
    (b.envelope.received, b.key).cmp(&(a.envelope.received, a.key))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mail(key: i64, account: i64, received: i64) -> Message {
        Message {
            key: MessageKey(key),
            account: AccountId(account),
            folder: FolderId(1),
            uid: 1,
            envelope: Envelope {
                subject: "secret".to_owned(),
                received,
                ..Envelope::default()
            },
            flags: Flags::default(),
            preview: "secret".to_owned(),
            has_attachments: false,
        }
    }

    #[test]
    fn the_bundled_inbox_shows_the_newest_first_across_addresses() {
        let mut mails = [
            mail(1, 1, 100),
            mail(2, 2, 300),
            mail(3, 1, 200),
            mail(4, 2, 200),
        ];

        mails.sort_by(inbox_order);

        assert_eq!(mails.map(|m| m.key.0), [2, 4, 3, 1]);
    }

    #[test]
    fn marking_changes_only_the_read_flag_and_moving_none() {
        let flags = Flags {
            flagged: true,
            ..Flags::default()
        };

        assert_eq!(
            Action::SetSeen(true).flags_after(flags),
            Flags {
                seen: true,
                ..flags
            }
        );
        assert_eq!(Action::Trash.flags_after(flags), flags);
        assert!(!Action::SetSeen(true).moves() && Action::MoveTo(FolderId(1)).moves());
        assert!(!Action::Star.moves() && Action::Star.flags_after(Flags::default()).flagged);
        assert_eq!(Action::Archive.role(), Some(FolderRole::Archive));
        assert_eq!(Action::Trash.role(), Some(FolderRole::Trash));
    }

    #[test]
    fn debug_output_says_nothing_of_the_content() {
        let attachment = Attachment {
            name: "secret.pdf".to_owned(),
            media_type: "application/pdf".to_owned(),
            size: 1,
            part: 2,
        };

        let written = format!("{:?} {attachment:?}", mail(1, 1, 1));

        assert!(!written.contains("secret"), "{written}");
    }
}
