//! What is said about the Microsoft login.

use super::Text;

/// Heading for Microsoft addresses in a build without the login.
pub const MICROSOFT_HELP: Text = Text::new(
    "Diese Adresse geht hier nicht",
    "This address does not work here",
);
/// Why they cannot be added then.
pub const MICROSOFT_DETAIL: Text = Text::new(
    "Outlook und Hotmail erlauben keine Passwörter mehr, und diese Version von Clove Mail wurde ohne die Anmeldung bei Microsoft gebaut.",
    "Outlook and Hotmail no longer take passwords, and this version of Clove Mail was built without the Microsoft login.",
);
/// Link for an address of another domain that Microsoft runs.
pub const USE_MICROSOFT: Text = Text::new("Mit Microsoft anmelden", "Sign in with Microsoft");
/// Main button that opens the browser.
pub const SIGN_IN: Text = Text::new("Bei Microsoft anmelden", "Sign in to Microsoft");
/// Link of a saved address.
pub const SIGN_IN_AGAIN: Text = Text::new("Neu anmelden", "Sign in again");
/// Heading before the login.
pub const LOGIN_HELP: Text = Text::new("Anmeldung bei Microsoft", "Sign in with Microsoft");
/// What happens at the login.
pub const LOGIN_DETAIL: Text = Text::new(
    "Dein Browser öffnet sich, dort meldest du dich an und erlaubst den Zugriff. Clove Mail sieht dein Passwort nicht. Bei Outlook.com muss IMAP eingeschaltet sein: Einstellungen, E-Mail, Weiterleitung und IMAP.",
    "Your browser opens, there you sign in and allow the access. Clove Mail never sees your password. At Outlook.com IMAP has to be on: Settings, Mail, Forwarding and IMAP.",
);
/// Main button while the browser is waited for.
pub const WAITING_FOR_BROWSER: Text =
    Text::new("Wartet auf den Browser …", "Waiting for the browser …");
/// Heading meanwhile.
pub const WAITING_HELP: Text = Text::new("Weiter im Browser", "Continue in the browser");
/// Below it.
pub const WAITING_DETAIL: Text = Text::new(
    "Melde dich dort an. Clove Mail wartet bis zu fünf Minuten.",
    "Sign in there. Clove Mail waits for up to five minutes.",
);
/// Button.
pub const OPEN_BROWSER_AGAIN: Text =
    Text::new("Browser noch einmal öffnen", "Open the browser again");
/// What the browser shows at the end.
pub const LOGIN_PAGE: Text = Text::new(
    "Du kannst dieses Fenster schließen.",
    "You can close this window.",
);
/// The user or an organization said no.
pub const LOGIN_DENIED: Text = Text::new(
    "Die Anmeldung wurde nicht erlaubt. Verlangt deine Uni oder Firma eine Freigabe, kann die nur der Administrator geben.",
    "The sign in was not allowed. If your university or company asks for an approval, only the administrator can give it.",
);
/// Nobody came back from the browser.
pub const LOGIN_TIMED_OUT: Text = Text::new(
    "Die Anmeldung wurde nicht abgeschlossen. Versuche es noch einmal.",
    "The sign in was not finished. Try again.",
);
/// No way to Microsoft.
pub const LOGIN_OFFLINE: Text = Text::new(
    "Microsoft ist nicht erreichbar. Prüfe deine Internetverbindung.",
    "Microsoft cannot be reached. Check your internet connection.",
);
/// Anything else.
pub const LOGIN_FAILED: Text = Text::new(
    "Die Anmeldung hat nicht geklappt. Versuche es noch einmal.",
    "The sign in did not work. Try again.",
);
/// The saved login of an address is not valid any more.
pub const LOGIN_EXPIRED: Text = Text::new(
    "Die Anmeldung bei Microsoft ist abgelaufen. Melde dich neu an.",
    "The Microsoft sign in has expired. Sign in again.",
);
/// Beside it in the notice.
pub const MAILS_STAY: Text = Text::new(
    "Geladene Mails bleiben lesbar.",
    "Loaded mails stay readable.",
);
/// The mark of such an address in the side panel.
pub const EXPIRED_MARK: Text = Text::new("Anmeldung abgelaufen", "Sign in expired");
/// A mail of the outbox whose Microsoft login was not taken.
pub const SEND_AFTER_SIGN_IN: Text = Text::new(
    "Die Anmeldung bei Microsoft hat nicht geklappt. Melde dich neu an und versuche es noch einmal.",
    "The Microsoft sign in did not work. Sign in again, then try again.",
);
/// The saved login of an address is not there.
pub const LOGIN_GONE: Text = Text::new(
    "Die gespeicherte Anmeldung fehlt. Melde dich neu an.",
    "The saved sign in is missing. Sign in again.",
);
/// The mailbox does not take a finished login.
pub const MICROSOFT_REJECTED: Text = Text::new(
    "Das Postfach hat die Anmeldung abgelehnt. Schalte IMAP ein (Outlook.com: Einstellungen, E-Mail, Weiterleitung und IMAP) und prüfe, ob du im Browser diese Adresse gewählt hast. Eine Uni oder Firma kann IMAP auch sperren, dann geht diese Adresse nicht.",
    "The mailbox rejected the sign in. Switch IMAP on (Outlook.com: Settings, Mail, Forwarding and IMAP) and check that you picked this address in the browser. A university or company can also block IMAP, then this address does not work.",
);
/// Said before the two addresses, when another account was picked in the browser.
pub const SIGNED_IN_AS: Text = Text::new("Angemeldet hast du dich als", "You signed in as");
/// Said before the typed one.
pub const PICK_INSTEAD: Text =
    Text::new("Melde dich neu an und wähle dort", "Sign in again and pick");
/// Button to the page of Microsoft about IMAP.
pub const IMAP_PAGE: Text = Text::new("Anleitung zu IMAP öffnen", "Open the guide to IMAP");
/// Button after a login that was not allowed.
pub const COPY_REQUEST: Text = Text::new(
    "Text für den Administrator kopieren",
    "Copy a text for the administrator",
);
/// What it copies.
pub const ADMIN_REQUEST: Text = Text::new(
    "Hallo, ich möchte mein Postfach mit dem Mailprogramm Clove Mail nutzen. Dafür braucht die App eine Freigabe für IMAP und SMTP mit Anmeldung bei Microsoft. Könnt ihr sie freigeben? Danke!",
    "Hello, I would like to use my mailbox with the mail program Clove Mail. The app needs an approval for IMAP and SMTP with Microsoft sign in. Could you approve it? Thank you!",
);
/// Heading for a saved address that sends through Graph.
pub const GRAPH_HELP: Text = Text::new(
    "Senden über Microsoft Graph",
    "Sending through Microsoft Graph",
);
/// Why, and what to do if it fails.
pub const GRAPH_DETAIL: Text = Text::new(
    "Der Server von Microsoft zum Senden nimmt diese Adresse nicht an, deshalb sendet Clove Mail über Microsoft Graph. Dafür braucht es deine Erlaubnis im Browser.",
    "Microsoft's server for sending does not take this address, so Clove Mail sends through Microsoft Graph. That needs your permission in the browser.",
);
/// Link that asks for it.
pub const ALLOW_SENDING: Text = Text::new("Senden erlauben", "Allow sending");
