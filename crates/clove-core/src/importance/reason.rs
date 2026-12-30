//! The one table of signs and what they weigh.

use jiff::civil::Date;

/// From this many points a mail is important.
pub const IMPORTANT: i32 = 40;

/// One sign a mail shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// The user marked it with a star. Decides.
    Starred,
    /// Its sender, or a rule, says it is always important. Decides.
    AlwaysImportant,
    /// Its sender, or a rule, says it never is. Decides.
    NeverImportant,
    /// It looks like spam. Decides.
    Spam,
    /// It answers a mail of the user.
    ReplyToMine,
    /// The user has written to the sender before.
    KnownSender,
    /// It went to the user and nobody else.
    OnlyMe,
    /// It names this day.
    Deadline(Date),
    /// It asks the user something.
    Question,
    /// The sender marked it as urgent.
    Urgent,
    /// The user only got a copy.
    CopyOnly,
    /// It came through a mailing list or is a newsletter.
    List,
    /// Nobody reads answers to its sender.
    NoReply,
}

impl Reason {
    /// What it adds. The signs that decide on their own add nothing.
    #[must_use]
    pub const fn points(self) -> i32 {
        match self {
            Self::Starred | Self::AlwaysImportant | Self::NeverImportant | Self::Spam => 0,
            Self::ReplyToMine => 40,
            Self::KnownSender => 25,
            Self::OnlyMe | Self::Deadline(_) => 15,
            Self::Question => 10,
            Self::Urgent => 5,
            Self::CopyOnly => -15,
            Self::NoReply => -20,
            Self::List => -40,
        }
    }
}
