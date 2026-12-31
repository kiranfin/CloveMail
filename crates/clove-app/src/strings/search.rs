//! The texts of the search and of looking through an open mail.

use super::Text;

/// The button that opens the search, and the name of its field.
pub const SEARCH: Text = Text::new("Suchen", "Search");
/// Keys of the search.
pub const SEARCH_KEYS: Text = Text::new("Strg+K", "Ctrl+K");
/// The cross of the search field.
pub const END_SEARCH: Text = Text::new("Suche beenden", "End search");
/// Heading of the list before there is a result.
pub const SEARCH_TITLE: Text = Text::new("Suche", "Search");
/// After the number of results.
pub const HITS: Text = Text::new("Treffer", "results");
/// The same for one.
pub const ONE_HIT: Text = Text::new("1 Treffer", "1 result");
/// Where was searched.
pub const IN_ALL_ADDRESSES: Text = Text::new("in allen Adressen", "in all addresses");
/// While nothing is typed.
pub const SEARCH_HINT: Text = Text::new("Tippe, um zu suchen", "Type to search");
/// Below it, how filters are typed.
pub const SEARCH_HINT_DETAIL: Text = Text::new(
    "Absender, Empfänger, Betreff, Anhänge und Text. Auch als Filter wie von:anna oder hat:anhang.",
    "Senders, recipients, subjects, files and texts. Also as filters like from:anna or has:attachment.",
);
/// While the first results are read.
pub const SEARCHING: Text = Text::new("Wird gesucht …", "Searching …");
/// No mail fits.
pub const NOTHING_FOUND: Text = Text::new("Nichts gefunden", "Nothing found");
/// The database could not be searched.
pub const SEARCH_FAILED: Text = Text::new("Die Suche ging nicht", "The search did not work");
/// Below the list while there are more results than it shows.
pub const NEWEST_SHOWN: Text = Text::new("Die neuesten werden angezeigt:", "The newest are shown:");
/// Why a result may be missing.
pub const OLDER_NOT_HERE: Text = Text::new(
    "Texte, die älter als 90 Tage sind, liegen nicht auf diesem PC.",
    "Texts older than 90 days are not on this PC.",
);
/// The button that asks the servers.
pub const SEARCH_SERVER: Text = Text::new("Auch auf dem Server suchen", "Search the server too");
/// While they are asked.
pub const SEARCHING_SERVER: Text =
    Text::new("Wird auf dem Server gesucht …", "Searching the server …");
/// Once all answered.
pub const SERVER_SEARCHED: Text =
    Text::new("Auch auf dem Server gesucht.", "Searched the server too.");
/// Not every address answered.
pub const SERVER_FAILED: Text = Text::new(
    "Nicht alle Adressen konnten auf dem Server durchsucht werden.",
    "Not every address could be searched on its server.",
);
/// Said for the sign of a mail with files.
pub const HAS_FILES: Text = Text::new("Mit Anhang", "Has attachments");

/// Chip: only mails with files.
pub const CHIP_ATTACHMENT: Text = Text::new("Mit Anhang", "Has attachment");
/// Chip: only unread mails.
pub const CHIP_UNREAD: Text = Text::new("Ungelesen", "Unread");
/// Chip of the sender.
pub const CHIP_FROM: Text = Text::new("Von", "From");
/// Chip of the recipients.
pub const CHIP_TO: Text = Text::new("An", "To");
/// Chip of the subject.
pub const CHIP_SUBJECT: Text = Text::new("Betreff", "Subject");
/// Chip of the folder.
pub const CHIP_FOLDER: Text = Text::new("Ordner", "Folder");
/// Chip of the time.
pub const CHIP_TIME: Text = Text::new("Zeitraum", "Time");
/// Chip of a first day.
pub const CHIP_AFTER: Text = Text::new("Ab", "From");
/// Chip of a day before which.
pub const CHIP_BEFORE: Text = Text::new("Vor", "Before");
/// What typing a sender filter begins with.
pub const TYPED_FROM: Text = Text::new("von:", "from:");
/// The same for a recipient.
pub const TYPED_TO: Text = Text::new("an:", "to:");

/// Choice of a time.
pub const LAST_WEEK: Text = Text::new("Letzte 7 Tage", "Last 7 days");
/// Choice of a time.
pub const LAST_MONTH: Text = Text::new("Letzte 30 Tage", "Last 30 days");
/// Choice of a time.
pub const THIS_YEAR: Text = Text::new("Dieses Jahr", "This year");
/// Choice of a time.
pub const LAST_YEAR: Text = Text::new("Letztes Jahr", "Last year");

/// Menu entry and name of the field that looks through the open mail.
pub const FIND_IN_MAIL: Text = Text::new("In der Mail suchen", "Find in mail");
/// Keys of it.
pub const FIND_KEYS: Text = Text::new("Strg+F", "Ctrl+F");
/// Between the number of a match and how many there are.
pub const FIND_OF: Text = Text::new("von", "of");
/// The words are not in the mail.
pub const FIND_NOTHING: Text = Text::new("Kein Treffer", "No match");
/// Arrow to the match before.
pub const FIND_BEFORE: Text = Text::new("Vorheriger Treffer", "Previous match");
/// Arrow to the next match.
pub const FIND_NEXT: Text = Text::new("Nächster Treffer", "Next match");
/// The cross of the field.
pub const FIND_CLOSE: Text = Text::new("Suche in der Mail schließen", "Close find");
