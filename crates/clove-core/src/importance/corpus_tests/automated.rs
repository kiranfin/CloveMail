//! Mails that programs send.

#![expect(clippy::too_many_lines, reason = "tables of made up mails")]

use super::check;
use crate::{importance::test_mail::mail, kinds::Kind::*};

#[test]
fn orders_and_deliveries() {
    check(vec![
        (
            mail(
                "noreply@shop.example",
                "Deine Bestellung ist da",
                "Abholbereit.",
            )
            .only_me(),
            Some(Orders),
        ),
        (
            mail(
                "noreply@shop.example",
                "Versandbestätigung",
                "Lieferung bis 02.01.",
            )
            .only_me(),
            Some(Orders),
        ),
        (
            mail(
                "noreply@post.example",
                "Dein Paket kommt heute",
                "Zwischen 10 und 12 Uhr.",
            )
            .only_me(),
            Some(Orders),
        ),
        (
            mail(
                "rechnung@netz.example",
                "Rechnung Dezember",
                "Betrag wird abgebucht.",
            )
            .only_me(),
            Some(Orders),
        ),
        (
            mail(
                "billing@cloud.example",
                "Invoice 2026-12",
                "Your payment is due by Jan 12.",
            )
            .only_me(),
            Some(Orders),
        ),
        (
            mail(
                "orders@store.example",
                "Your order has shipped",
                "Track your parcel.",
            )
            .only_me()
            .bulk(),
            Some(Orders),
        ),
        (
            mail(
                "noreply@bahn.example",
                "Buchungsbestätigung 3 Nächte",
                "Gute Reise.",
            )
            .only_me(),
            Some(Other),
        ),
        (
            mail("noreply@pay.example", "Zahlung erhalten", "Danke.").only_me(),
            Some(Orders),
        ),
        (
            mail(
                "shop@books.example",
                "Lieferung verzögert",
                "Sie kommt am 06.01.",
            )
            .only_me(),
            Some(Orders),
        ),
        (
            mail(
                "noreply@shop.example",
                "Delivery update",
                "Arriving tomorrow.",
            )
            .only_me(),
            Some(Orders),
        ),
    ]);
}

#[test]
fn newsletters_and_lists() {
    check(vec![
        (
            mail(
                "news@shop.example",
                "Nur bis Freitag: 20 Prozent",
                "Willst du sparen?",
            )
            .only_me()
            .bulk(),
            Some(Newsletters),
        ),
        (
            mail(
                "newsletter@mag.example",
                "Die Woche",
                "Was liest du gerade?",
            )
            .only_me()
            .list(),
            Some(Newsletters),
        ),
        (
            mail(
                "verein@club.example",
                "Einladung zur Versammlung",
                "Kommt ihr am 20.01.?",
            )
            .list()
            .known(),
            Some(Newsletters),
        ),
        (
            mail("dev@lists.example", "Re: Release", "Can you test it?")
                .list()
                .reply(),
            Some(Newsletters),
        ),
        (
            mail(
                "noreply@social.example",
                "Du hast neue Nachrichten",
                "Schau rein.",
            )
            .only_me()
            .bulk(),
            Some(Newsletters),
        ),
        (
            mail(
                "angebote@travel.example",
                "Flüge ab 29 Euro",
                "Buche bis 31.12.",
            )
            .only_me()
            .bulk(),
            Some(Newsletters),
        ),
        (
            mail("news@games.example", "Winter Sale", "Are you ready?").bulk(),
            Some(Newsletters),
        ),
        (
            mail("digest@forum.example", "Daily digest", "New posts.").list(),
            Some(Newsletters),
        ),
        (
            mail("hello@app.example", "Jahresrückblick", "Wie war dein Jahr?")
                .only_me()
                .bulk(),
            Some(Newsletters),
        ),
        (
            mail(
                "news@shop.example",
                "Dein Gutschein code 5000",
                "Jetzt einlösen.",
            )
            .bulk(),
            Some(Newsletters),
        ),
    ]);
}

#[test]
fn notices_of_shared_work() {
    check(vec![
        (
            mail(
                "notifications@github.com",
                "[app] Build failed",
                "The run failed.",
            )
            .list(),
            Some(Collaboration),
        ),
        (
            mail(
                "notifications@github.com",
                "Re: [app] Review",
                "Could you look at this?",
            )
            .list()
            .reply(),
            Some(Collaboration),
        ),
        (
            mail(
                "jira@firma.atlassian.net",
                "Ticket APP-7",
                "You were assigned.",
            )
            .only_me(),
            Some(Collaboration),
        ),
        (
            mail(
                "drive-shares-noreply@google.com",
                "Dokument geteilt",
                "Anna hat etwas geteilt.",
            )
            .only_me(),
            Some(Collaboration),
        ),
        (
            mail(
                "no-reply@slack.com",
                "New messages",
                "Do you have a minute?",
            )
            .only_me(),
            Some(Collaboration),
        ),
    ]);
}
