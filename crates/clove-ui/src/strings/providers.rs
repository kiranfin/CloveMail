//! The texts about the providers of mail: their names and what each needs.

use clove_core::mail::Provider;

use super::Text;

/// In front of the tiles in the dialog of an address.
pub const PROVIDER: Text = Text::new("Anbieter", "Provider");
/// The choice that finds the provider from the address.
pub const PROVIDER_AUTOMATIC: Text = Text::new("Automatisch", "Automatic");
/// In front of the provider that was found.
pub const RECOGNIZED: Text = Text::new("Erkannt:", "Detected:");
/// Said when the address names no known provider.
pub const NOT_RECOGNIZED: Text = Text::new(
    "Nicht erkannt. Prüfe die Server-Einstellungen.",
    "Not recognized. Check the server settings.",
);

/// The name of a provider.
#[must_use]
pub const fn provider_name(provider: Provider) -> Text {
    match provider {
        Provider::Gmail => Text::new("Google", "Google"),
        Provider::Microsoft => Text::new("Microsoft", "Microsoft"),
        Provider::Gmx => Text::new("GMX", "GMX"),
        Provider::WebDe => Text::new("WEB.DE", "WEB.DE"),
        Provider::ICloud => Text::new("iCloud", "iCloud"),
        Provider::Yahoo => Text::new("Yahoo", "Yahoo"),
        Provider::TOnline => Text::new("T-Online", "T-Online"),
        Provider::Other => Text::new("Anderer", "Other"),
    }
}

/// The heading and the text of what has to be done before a password works there. Microsoft
/// has its login instead.
#[must_use]
pub const fn provider_help(provider: Provider) -> Option<(Text, Text)> {
    Some(match provider {
        Provider::Gmx => (GMX_HELP, IMAP_HELP),
        Provider::WebDe => (WEBDE_HELP, IMAP_HELP),
        Provider::Gmail => (GMAIL_HELP, APP_PASSWORD_HELP),
        Provider::ICloud => (ICLOUD_HELP, ICLOUD_DETAIL),
        Provider::Yahoo => (YAHOO_HELP, YAHOO_DETAIL),
        Provider::TOnline => (T_ONLINE_HELP, T_ONLINE_DETAIL),
        Provider::Microsoft | Provider::Other => return None,
    })
}

const GMX_HELP: Text = Text::new("IMAP bei GMX einschalten", "Switch IMAP on at GMX");
const WEBDE_HELP: Text = Text::new("IMAP bei WEB.DE einschalten", "Switch IMAP on at WEB.DE");
const IMAP_HELP: Text = Text::new(
    "Melde dich im Browser an und erlaube in den E-Mail-Einstellungen unter POP3/IMAP den Zugriff. Mit Zwei-Faktor-Anmeldung brauchst du ein anwendungsspezifisches Passwort.",
    "Sign in with your browser and allow access in the mail settings under POP3/IMAP. With two factor sign in you need an application specific password.",
);
const GMAIL_HELP: Text = Text::new(
    "Gmail braucht ein App-Passwort",
    "Gmail needs an app password",
);
const APP_PASSWORD_HELP: Text = Text::new(
    "Dein normales Passwort geht hier nicht. Schalte im Google-Konto die Bestätigung in zwei Schritten ein und erstelle unter \"App-Passwörter\" eines für Clove Mail.",
    "Your usual password does not work here. Turn on 2-Step Verification in your Google account and create one for Clove Mail under \"App passwords\".",
);
const ICLOUD_HELP: Text = Text::new(
    "iCloud braucht ein app-spezifisches Passwort",
    "iCloud needs an app-specific password",
);
const ICLOUD_DETAIL: Text = Text::new(
    "Dein normales Passwort geht hier nicht. Melde dich auf account.apple.com an und erstelle unter \"App-spezifische Passwörter\" eines für Clove Mail.",
    "Your usual password does not work here. Sign in at account.apple.com and create one for Clove Mail under \"App-Specific Passwords\".",
);
const YAHOO_HELP: Text = Text::new(
    "Yahoo braucht ein App-Passwort",
    "Yahoo needs an app password",
);
const YAHOO_DETAIL: Text = Text::new(
    "Dein normales Passwort geht hier nicht. Erstelle in den Sicherheitseinstellungen deines Yahoo-Kontos ein App-Passwort für Clove Mail.",
    "Your usual password does not work here. Create an app password for Clove Mail in the security settings of your Yahoo account.",
);
const T_ONLINE_HELP: Text = Text::new(
    "T-Online braucht ein Passwort für E-Mail-Programme",
    "T-Online needs a password for mail programs",
);
const T_ONLINE_DETAIL: Text = Text::new(
    "Das Passwort deines Kundenkontos geht hier nicht. Lege im E-Mail-Center unter \"Passwörter\" eines für E-Mail-Programme an.",
    "The password of your customer account does not work here. Create one for mail programs in the E-Mail-Center under \"Passwörter\".",
);
