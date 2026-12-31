use super::{
    facts::facts,
    signs::{Sign, signs},
    words::words,
};

#[track_caller]
fn shows(sign: Sign, sentences: &[&str]) {
    for sentence in sentences {
        let words = words(sentence);
        let found = signs(sentence, &words, &facts(&words));
        assert!(found.contains(&sign), "{sentence}: {found:?}");
    }
}

#[track_caller]
fn lacks(sign: Sign, sentences: &[&str]) {
    for sentence in sentences {
        let words = words(sentence);
        let found = signs(sentence, &words, &facts(&words));
        assert!(!found.contains(&sign), "{sentence}: {found:?}");
    }
}

#[test]
fn refusals_in_both_languages() {
    shows(
        Sign::Refusal,
        &[
            "Wir können Ihnen die Wohnung nicht anbieten.",
            "Der Kurs fällt leider aus.",
            "We are not able to include your talk.",
            "The meeting is cancelled.",
        ],
    );
}

#[test]
fn changes_in_both_languages_unless_nothing_changes() {
    shows(
        Sign::Change,
        &[
            "Der Termin verschiebt sich.",
            "Der Preis geht von 31,2 auf 34,8 Cent.",
            "It now leaves at 6:40 instead of 11:15.",
            "The room moved to the canteen.",
        ],
    );
    lacks(
        Sign::Change,
        &[
            "An der Dosierung ändert sich nichts.",
            "The price has not changed.",
            "Ein Ausdruck ist nicht mehr nötig.",
        ],
    );
}

#[test]
fn requests_and_questions_in_both_languages() {
    shows(
        Sign::Request,
        &[
            "Bitte schick mir das Formular.",
            "Könntest du kurz helfen?",
            "Please send us the form.",
            "Could you bring a dessert?",
        ],
    );
    shows(
        Sign::Question,
        &["Kommst du am Samstag?", "Do you have time?"],
    );
    lacks(Sign::Question, &["Wer weiß das schon?"]);
}

#[test]
fn deadlines_and_days_in_both_languages() {
    shows(
        Sign::Deadline,
        &[
            "Zahlbar bis zum 14.01.2027.",
            "Antwort bis Freitag genügt.",
            "Sie haben innerhalb von zwei Wochen Zeit.",
            "Confirm by 10 January.",
            "We keep it until Monday.",
        ],
    );
    lacks(
        Sign::Deadline,
        &["It takes place by video.", "Wasser ist bis 5 Uhr erlaubt."],
    );
    shows(
        Sign::Day,
        &[
            "Am 6. März in der Werkstatt.",
            "Stand 31.01.",
            "On January 20th we renew.",
            "See you on Tuesday.",
        ],
    );
    lacks(Sign::Day, &["Version 1.5 ist da.", "Es sind 31,2 Cent."]);
}

#[test]
fn amounts_and_times_of_day() {
    shows(
        Sign::Amount,
        &[
            "Zu zahlen sind 184,90 EUR.",
            "Das sind 34,8 Cent.",
            "We charge $240 a year.",
            "A fee of 23.18 GBP applies.",
            "Das kostet 50 Franken.",
        ],
    );
    lacks(Sign::Amount, &["Es sind 8 Kilogramm."]);
    shows(
        Sign::Time,
        &["Um 14:30 Uhr.", "Ab 9 Uhr.", "At 7 pm sharp."],
    );
}

#[test]
fn rights_and_things_ready_or_needed() {
    shows(
        Sign::Right,
        &[
            "Sie können bis März widersprechen.",
            "You get a full refund.",
        ],
    );
    shows(
        Sign::Ready,
        &[
            "Ihr Rezept liegt ab sofort bereit.",
            "Dafür ist eine Unterschrift nötig.",
            "A customs charge has to be paid.",
        ],
    );
    lacks(
        Sign::Ready,
        &[
            "Ein Termin ist nicht erforderlich.",
            "No signature is needed.",
        ],
    );
}

#[test]
fn sums_events_and_what_cannot_wait() {
    shows(
        Sign::Sum,
        &["Gesamtbetrag 131,85 EUR.", "We will charge your card."],
    );
    shows(
        Sign::Event,
        &[
            "Ich lade zum Elternabend ein.",
            "We invite you to an interview.",
        ],
    );
    shows(
        Sign::Pressing,
        &[
            "Ändere sofort dein Passwort.",
            "Please stop using it immediately.",
        ],
    );
}

#[test]
fn thanks_advertising_and_mere_politeness_weigh_against() {
    shows(
        Sign::Pleasantry,
        &[
            "Vielen Dank für Ihren Auftrag.",
            "Thank you for your order.",
        ],
    );
    shows(
        Sign::OnlyPolite,
        &[
            "Bitte antworten Sie nicht auf diese Mail.",
            "Please do not reply to this email.",
        ],
    );
}

#[test]
fn what_ends_or_has_to_be_paid_in_both_languages() {
    shows(
        Sign::Due,
        &[
            "Der Betrag ist am 10. Januar fällig.",
            "Die Domain läuft am 19. Januar ab.",
            "Das Paket liegt nur noch bis Freitag dort.",
            "Your password will expire on 4 January.",
            "All three books are due on 7 January.",
        ],
    );
    lacks(Sign::Due, &["Der Zug läuft pünktlich ein."]);
}

#[test]
fn a_yes_the_reader_waited_for_in_both_languages() {
    shows(
        Sign::Acceptance,
        &[
            "Ihre Brille ist abholbereit.",
            "Ihr Antrag wurde gestern bewilligt.",
            "We are pleased to offer you the position.",
            "Your glasses are ready for collection.",
        ],
    );
    lacks(Sign::Acceptance, &["Wir freuen uns auf Sie."]);
}

#[test]
fn delays_and_closures_count_as_refusals() {
    shows(
        Sign::Refusal,
        &[
            "Am Freitag entfällt der Unterricht.",
            "Morgen wird das Wasser abgestellt.",
            "Die Lieferung verzögert sich.",
            "The shipment has been delayed.",
            "You will stop receiving new messages.",
        ],
    );
}
