use super::{Sentence, Situation, glance};
use crate::mail_html::{from_plain, parse};

/// Words without any sign, so that a mail is long enough to get sentences.
const FILLER: &str = "Der Garten liegt still und grau, die Vögel kommen an das Haus und \
    der Kater schaut ihnen lange aus dem Fenster zu. Am Abend wird es früh dunkel, dann \
    sitzen alle in der Küche und erzählen von alten Reisen, von Bergen, Seen und langen \
    Wegen durch den Wald, während der Tee auf dem Tisch langsam kalt wird und niemand \
    daran denkt, das Licht anzumachen oder das Radio einzuschalten, weil es so ruhig ist.";

/// A long plain mail with `text` in front.
fn mail(text: &str) -> String {
    format!("{text}\n\n{FILLER}")
}

fn of(text: &str, situation: Situation) -> Vec<String> {
    let shown = glance(&from_plain(&mail(text)), situation);
    shown.into_iter().map(|one| one.text).collect()
}

fn plain(text: &str) -> Vec<String> {
    of(text, Situation::default())
}

#[test]
fn sentences_are_copied_word_for_word_with_their_place() {
    let html = format!(
        "<p>Hallo Kim,</p><p>bitte überweise <b>40 Euro</b> bis Freitag.</p><p>{FILLER}</p>"
    );
    let document = parse(&html);

    let shown = glance(&document, Situation::default());

    let [
        Sentence {
            paragraph,
            range,
            text,
            ..
        },
    ] = shown.as_slice()
    else {
        panic!("{shown:?}");
    };
    assert_eq!(text, "bitte überweise 40 Euro bis Freitag.");
    assert_eq!(
        &document.paragraphs()[*paragraph].text()[range.clone()],
        text
    );
}

#[test]
fn a_greeting_and_a_wrapped_line_are_not_part_of_the_words() {
    assert_eq!(
        plain("Hallo Kim,\nbitte überweise 40 Euro\nbis Freitag."),
        ["bitte überweise 40 Euro bis Freitag."]
    );
}

#[test]
fn quotes_signatures_and_small_print_are_not_read() {
    for text in [
        "> Bitte überweise 40 Euro bis Freitag.",
        "--\nBitte überweise 40 Euro bis Freitag.",
        "On Monday Jo wrote:\nBitte überweise 40 Euro bis Freitag.",
        "This is confidential. Please delete it by Friday or pay 40 EUR.",
    ] {
        assert_eq!(plain(text), [""; 0], "{text}");
    }
}

#[test]
fn spam_forged_senders_and_codes_get_nothing() {
    let text = "Bitte überweise 40 Euro bis Freitag.";
    let yes = true;
    for situation in [
        Situation {
            spam: yes,
            ..Situation::default()
        },
        Situation {
            forged: yes,
            ..Situation::default()
        },
        Situation {
            code: yes,
            ..Situation::default()
        },
    ] {
        assert_eq!(of(text, situation), [""; 0], "{situation:?}");
    }
}

#[test]
fn a_short_mail_gets_nothing() {
    let document = from_plain("Bitte überweise 40 Euro bis Freitag.");

    assert_eq!(glance(&document, Situation::default()), []);
}

#[test]
fn a_newsletter_speaks_only_of_a_changed_price_or_contract() {
    let newsletter = Situation {
        newsletter: true,
        ..Situation::default()
    };

    assert_eq!(
        of(
            "Bitte sichere dir bis Freitag alles für 9 Euro.",
            newsletter
        ),
        [""; 0]
    );
    assert_eq!(
        of(
            "Der Preis deines Abos steigt ab 1. März auf 12 Euro.",
            newsletter
        ),
        ["Der Preis deines Abos steigt ab 1. März auf 12 Euro."]
    );
}

#[test]
fn a_change_without_its_new_value_brings_the_next_sentence_along() {
    assert_eq!(
        plain("Wir müssen den Termin am 12.01. leider verschieben. Neu geht es um 8 Uhr."),
        [
            "Wir müssen den Termin am 12.01. leider verschieben.",
            "Neu geht es um 8 Uhr."
        ]
    );
}

#[test]
fn at_most_three_in_the_order_of_the_mail_and_none_twice() {
    let shown = plain(
        "Bitte bring am Montag den Ausweis mit. Der Kurs am 9. Januar fällt aus. \
         Bitte überweise 40 Euro bis Freitag. Bitte antworte bis 3. Februar.",
    );
    assert_eq!(shown.len(), 3, "{shown:?}");
    assert!(shown[0].contains("Ausweis"), "{shown:?}");

    assert_eq!(
        plain("Bitte überweise 40 Euro bis Freitag. Bitte zahle 40 Euro bis Freitag.").len(),
        1
    );
}

#[test]
fn a_sentence_too_long_to_show_is_not_shortened() {
    let long = format!(
        "Bitte überweise 40 Euro bis Freitag{}.",
        ", und so weiter".repeat(25)
    );

    assert_eq!(plain(&long), [""; 0]);
}
