//! The texts of the spam filter.

use super::Text;

/// Tool, menu entry and link: the mail is spam.
pub const SPAM: Text = Text::new("Spam", "Spam");
/// The same for one that is not.
pub const NOT_SPAM: Text = Text::new("Kein Spam", "Not spam");
/// The key for both.
pub const SPAM_KEY: &str = "J";
/// Said for the sign of a marked mail.
pub const MARKED_SPAM: Text = Text::new("Sieht nach Spam aus", "Looks like spam");
/// Above a marked mail, why it is marked.
pub const SPAM_REASON: Text = Text::new(
    "Ähnelt Mails, die du als Spam markiert hast",
    "Resembles mails you marked as spam",
);
/// Above a mail in the spam folder.
pub const SPAM_INERT: Text = Text::new(
    "Im Spam-Ordner sind Links und Bilder aus",
    "Links and pictures are off in the spam folder",
);
/// The toast after one mail was said to be spam.
pub const ONE_SAID_SPAM: Text = Text::new("Als Spam markiert", "Marked as spam");
/// The same after the count.
pub const WERE_SAID_SPAM: Text = Text::new("als Spam markiert", "marked as spam");
/// The toast after one mail was brought back.
pub const ONE_SAID_GOOD: Text = Text::new("Zurück im Posteingang", "Back in the inbox");
/// The same after the count.
pub const WERE_SAID_GOOD: Text = Text::new("zurück im Posteingang", "back in the inbox");
/// Menu entry and title of the dialog.
pub const SPAM_FILTER: Text = Text::new("Spamfilter", "Spam filter");
/// The entry of the menu, which shows the filter in the settings.
pub const SPAM_FILTER_MENU: Text = Text::new("Spamfilter", "Spam filter");
/// In the dialog, what the filter is.
pub const SPAM_LOCAL: Text = Text::new(
    "Der Filter lernt nur auf diesem PC, aus dem, was du als Spam oder Kein Spam markierst.",
    "The filter learns on this PC only, from what you mark as spam or not spam.",
);
/// Nothing was learned yet.
pub const NOTHING_LEARNED: Text = Text::new("Noch nichts gelernt.", "Nothing learned yet.");
/// Before the two numbers of learned mails.
pub const LEARNED: Text = Text::new("Gelernt:", "Learned:");
/// After the number of spam mails.
pub const LEARNED_SPAM: Text = Text::new("Spam", "spam");
/// After the number of the others.
pub const LEARNED_GOOD: Text = Text::new("andere", "others");
/// While it has learned too little.
pub const TOO_LITTLE: Text = Text::new(
    "Er sagt erst etwas, wenn er von jeder Sorte 30 Mails kennt.",
    "It stays quiet until it knows 30 mails of each kind.",
);
/// Once it has learned enough.
pub const READY: Text = Text::new("Er markiert neue Mails.", "It marks new mails.");
/// Heading of the switches of the addresses.
pub const MOVE_SURE: Text = Text::new(
    "Sicheren Spam in den Spam-Ordner verschieben",
    "Move sure spam to the spam folder",
);
/// Below the switches.
pub const PROVIDER_LEARNS: Text = Text::new(
    "Auch Spam und Kein Spam verschieben die Mail beim Anbieter. Er kann daraus selbst lernen.",
    "Spam and Not spam move the mail at your provider too, which may learn from it.",
);
/// The button that learns once from the mails already there.
pub const LEARN_EXISTING: Text =
    Text::new("Aus vorhandenen Mails lernen", "Learn from existing mails");
/// What that does.
pub const LEARN_EXISTING_DETAIL: Text = Text::new(
    "Mails in den Spam-Ordnern gelten als Spam, beantwortete Mails als erwünscht.",
    "Mails in spam folders count as spam, answered mails as wanted.",
);
/// While that runs.
pub const LEARNING: Text = Text::new("Lernt aus deinen Mails …", "Learning from your mails …");
/// Before the two numbers of what was just learned.
pub const JUST_LEARNED: Text = Text::new("Neu gelernt:", "Newly learned:");
/// The button that forgets everything.
pub const FORGET: Text = Text::new("Gelerntes löschen", "Delete what was learned");
/// The same button once it asks.
pub const FORGET_SURE: Text = Text::new("Wirklich löschen", "Really delete");
/// When the filter cannot be read or written.
pub const SPAM_FAILED: Text = Text::new(
    "Der Spamfilter konnte nicht gelesen oder gespeichert werden.",
    "The spam filter could not be read or saved.",
);
/// In the question before an address is removed.
pub const FORGET_ADDRESS: Text = Text::new(
    "Auch löschen, was der Spamfilter aus ihr gelernt hat",
    "Also delete what the spam filter learned from it",
);
