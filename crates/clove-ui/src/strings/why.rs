//! Texts of why a mail is on the start page, what is said about senders and the answers that
//! are waited for.

use super::Text;

/// The link of the open line, and the heading of what it shows.
pub const WHY_HERE: Text = Text::new("Warum hier?", "Why here?");
/// What a click on it does.
pub const WHY_HINT: Text = Text::new(
    "Zeigt, warum die Mail hier steht",
    "Shows why the mail is here",
);
/// Before the sum of the points.
pub const WHY_TOTAL: Text = Text::new("Zusammen (ab 40 wichtig)", "Total (important from 40)");
/// A sign that counts for nothing on the line, but in the sum.
pub const WHY_URGENT: Text = Text::new("Als dringend markiert", "Marked as urgent");
/// A sign against importance.
pub const WHY_COPY: Text = Text::new("Du bist nur in Kopie", "You are only in Cc");
/// A sign against importance.
pub const WHY_LIST: Text = Text::new("Mailingliste oder Newsletter", "Mailing list or newsletter");
/// A sign against importance.
pub const WHY_NO_REPLY: Text =
    Text::new("Absender nimmt keine Antworten", "Sender takes no replies");
/// Button.
pub const ALWAYS_IMPORTANT: Text = Text::new("Immer wichtig", "Always important");
/// Button.
pub const NEVER_IMPORTANT: Text = Text::new("Nie wichtig", "Never important");
/// Before the sender, after "always important" was said.
pub const SAID_BEFORE: Text = Text::new("Mails von", "Mails from");
/// After the sender.
pub const SAID_ALWAYS: Text = Text::new("sind jetzt immer wichtig.", "are now always important.");
/// After the sender.
pub const SAID_NEVER: Text = Text::new("sind jetzt nie wichtig.", "are now never important.");
/// After the sender.
pub const SAID_NOTHING: Text = Text::new(
    "werden wieder nach ihren Zeichen beurteilt.",
    "are judged by their signs again.",
);

/// Heading of the own mails that wait for an answer.
pub const YOU_WAIT: Text = Text::new("Du wartest auf Antwort", "Waiting for a reply");
/// How long, for today.
pub const SINCE_TODAY: Text = Text::new("seit heute", "since today");
/// How long, for one day.
pub const SINCE_YESTERDAY: Text = Text::new("seit gestern", "since yesterday");
/// Before the count of days.
pub const SINCE: Text = Text::new("seit", "for");
/// After the count of days.
pub const DAYS: Text = Text::new("Tagen", "days");
/// The switch of the composer, and the menu entry of a sent mail.
pub const AWAIT_REPLY: Text = Text::new("Auf Antwort warten", "Wait for a reply");
/// The menu entry of a sent mail that waits.
pub const AWAIT_NO_MORE: Text =
    Text::new("Nicht mehr auf Antwort warten", "Stop waiting for a reply");
