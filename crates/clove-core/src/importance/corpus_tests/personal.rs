//! Mails from people, offices and strangers.

#![expect(clippy::too_many_lines, reason = "tables of made up mails")]

use super::{IMPORTANT, check};
use crate::{importance::test_mail::mail, kinds::Kind::*, mail::Checks};

#[test]
fn mails_from_people() {
    check(vec![
        (
            mail(
                "miriam@example.net",
                "Silvester",
                "Bringst du Nachtisch mit? Sag bis morgen.",
            )
            .only_me()
            .known(),
            IMPORTANT,
        ),
        (
            mail("anna@example.net", "Re: Route", "Sieht gut aus.").reply(),
            IMPORTANT,
        ),
        (
            mail("jonas@example.net", "Frohe Feiertage", "Euch alles Gute!").known(),
            Some(Personal),
        ),
        (
            mail("jonas@example.net", "Umzug", "Kannst du am 09.01. helfen?").known(),
            IMPORTANT,
        ),
        (
            mail("oma@example.net", "Fotos", "Hier sind die Bilder.")
                .only_me()
                .known(),
            IMPORTANT,
        ),
        (
            mail("tom@example.net", "Hallo", "Wir kennen uns noch nicht.").only_me(),
            Some(Personal),
        ),
        (
            mail(
                "tom@example.net",
                "Angebot Wohnung",
                "Hätten Sie bis Freitag Zeit für eine Besichtigung?",
            )
            .only_me(),
            IMPORTANT,
        ),
        (
            mail(
                "lea@uni.example",
                "Lerngruppe",
                "Treffen wir uns am Donnerstag?",
            )
            .known(),
            IMPORTANT,
        ),
        (
            mail(
                "lea@uni.example",
                "Lerngruppe",
                "Schickst du mir deine Notizen bis Donnerstag?",
            )
            .known(),
            IMPORTANT,
        ),
        (
            mail(
                "chef@firma.example",
                "Bericht",
                "Ich brauche ihn bis 04.01.",
            )
            .only_me()
            .known(),
            IMPORTANT,
        ),
        (
            mail("kollege@firma.example", "Zur Info", "Siehe unten.")
                .copy_only()
                .known(),
            Some(Personal),
        ),
        (
            mail("kollege@firma.example", "Termin", "Passt dir der 07.01.?")
                .copy_only()
                .known(),
            Some(Personal),
        ),
        (
            mail("max@example.net", "DRINGEND", "Ruf mich an!").urgent(),
            Some(Personal),
        ),
        (
            mail("max@example.net", "Konzert", "Willst du mit?").only_me(),
            Some(Personal),
        ),
        (
            mail("eva@example.net", "Re: Rezept", "Danke dir!")
                .reply()
                .only_me(),
            IMPORTANT,
        ),
    ]);
}

#[test]
fn mails_from_offices_and_companies() {
    check(vec![
        (
            mail(
                "pruefungsamt@uni.example",
                "Zur Klausur anmelden",
                "Die Anmeldung ist bis 08.01. möglich. Haben Sie Fragen?",
            )
            .only_me(),
            IMPORTANT,
        ),
        (
            mail(
                "bibliothek@uni.example",
                "Rückgabe bis 04.01.",
                "Bitte geben Sie zwei Bücher zurück.",
            )
            .only_me()
            .known(),
            IMPORTANT,
        ),
        (
            mail(
                "bibliothek@uni.example",
                "Neue Öffnungszeiten",
                "Ab sofort länger offen.",
            )
            .list(),
            Some(Newsletters),
        ),
        (
            mail(
                "verwaltung@haus.example",
                "Heizung",
                "Der Techniker kommt. Sind Sie am 05.01. da?",
            )
            .only_me()
            .known(),
            IMPORTANT,
        ),
        (
            mail(
                "service@stadtwerke.example",
                "Deine Jahresabrechnung",
                "Nachzahlung bis 15.01. fällig.",
            )
            .only_me(),
            Some(Orders),
        ),
        (
            mail(
                "service@bank.example",
                "Neue Bedingungen",
                "Sie gelten ab März.",
            )
            .only_me(),
            Some(Other),
        ),
        (
            mail(
                "info@praxis.example",
                "Ihr Termin",
                "Am 11.01. um 9 Uhr. Können Sie kommen?",
            )
            .only_me()
            .known(),
            IMPORTANT,
        ),
        (
            mail(
                "noreply@amt.example",
                "Bescheid liegt bereit",
                "Bitte bis 20.01. abholen.",
            )
            .only_me(),
            Some(Other),
        ),
        (
            mail(
                "noreply@uni.example",
                "Semesterbeitrag",
                "Fällig bis 15.01.",
            )
            .only_me(),
            Some(Other),
        ),
        (
            mail(
                "versicherung@post.example",
                "Dein Vertrag",
                "Alles bleibt wie es ist.",
            )
            .only_me(),
            Some(Personal),
        ),
    ]);
}

#[test]
fn codes_forgeries_and_spam() {
    check(vec![
        (
            mail("noreply@portal.example", "Dein Anmeldecode", "482 913").only_me(),
            Some(Other),
        ),
        (
            mail(
                "noreply@bank.example",
                "Sicherheitscode",
                "Ihr Code: 118204",
            )
            .only_me()
            .known(),
            Some(Other),
        ),
        (
            mail("security@app.example", "Your code", "Use 9921 to sign in.").only_me(),
            Some(Personal),
        ),
        (
            mail(
                "miriam@example.net",
                "Hilfe",
                "Kannst du mir Geld schicken?",
            )
            .known()
            .checks(Checks::Forged),
            Some(Personal),
        ),
        (
            mail("chef@firma.example", "Gutscheine", "Kaufst du welche?")
                .known()
                .checks(Checks::Failed),
            Some(Personal),
        ),
        (
            mail(
                "winner@spam.example",
                "Du hast gewonnen",
                "Willst du dein Geld?",
            )
            .only_me()
            .spam(),
            Some(Personal),
        ),
        (
            mail("anna@example.net", "Merken", "Für später.").starred(),
            IMPORTANT,
        ),
        (
            mail("news@shop.example", "Merkzettel", "Angebot.")
                .bulk()
                .starred(),
            IMPORTANT,
        ),
        (
            mail(
                "noreply@shop.example",
                "Re: Reklamation",
                "Wir haben Ihre Nachricht.",
            )
            .only_me()
            .reply(),
            Some(Other),
        ),
        (
            mail(
                "support@shop.example",
                "Re: Reklamation",
                "Können Sie uns ein Foto schicken?",
            )
            .only_me()
            .reply(),
            IMPORTANT,
        ),
    ]);
}
