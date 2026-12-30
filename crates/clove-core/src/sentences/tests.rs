use super::split;
use crate::mail_html::{Paragraph, from_plain, parse};

#[track_caller]
fn splits(text: &str, expected: &[&str]) {
    assert_eq!(split(text).collect::<Vec<_>>(), expected, "{text}");
}

/// The sentences of each paragraph of a mail, one after the other.
fn of_html(html: &str) -> Vec<String> {
    let document = parse(html);
    let texts = document.paragraphs().into_iter().map(Paragraph::text);
    texts
        .flat_map(|text| split(&text).map(str::to_owned).collect::<Vec<_>>())
        .collect()
}

#[test]
fn full_stops_questions_and_exclamations_end_sentences() {
    splits(
        "Es geht los. Kommst du?  Ja! Na… Gut",
        &["Es geht los.", "Kommst du?", "Ja!", "Na…", "Gut"],
    );
}

#[test]
fn marks_behind_the_end_belong_to_the_sentence() {
    splits(
        "Er rief: \"Komm!\" (Sie kam.) Dann nichts.",
        &["Er rief: \"Komm!\"", "(Sie kam.)", "Dann nichts."],
    );
}

#[test]
fn a_mark_inside_a_word_ends_none() {
    splits(
        "Siehe https://a.example/x?y=1.5 und www.example.org dort.",
        &["Siehe https://a.example/x?y=1.5 und www.example.org dort."],
    );
}

#[test]
fn abbreviations_end_none() {
    for text in [
        "Bitte fragen Sie Dr. Seidel oder Prof. J. Berg.",
        "Bringen Sie z. B. den Ausweis mit, d.h. das Original, Nr. 4 bzw. ggf. beide.",
        "Please bring a photo, e.g. your passport, to Mr. Hill.",
        "Hr. Dr. med. Brandt wartet in Zi. 214 insg. zwei Stunden.",
        "Äpfel, Birnen usw. und max. 5 Stück von No. 7.",
    ] {
        splits(text, &[text]);
    }
}

#[test]
fn some_abbreviations_also_end_a_sentence() {
    splits(
        "Wir haben Stifte, Papier usw. Bitte nichts kaufen. The answer is no. Sorry.",
        &[
            "Wir haben Stifte, Papier usw.",
            "Bitte nichts kaufen.",
            "The answer is no.",
            "Sorry.",
        ],
    );
}

#[test]
fn a_number_with_a_full_stop_ends_one_only_as_a_whole_date() {
    splits(
        "Wir kommen am 12. Januar zum 3. Mal.",
        &["Wir kommen am 12. Januar zum 3. Mal."],
    );
    splits(
        "Das gilt bis zum 31.01. Bei Auftrag sparen Sie. Stand 01.12.2026. Neu ist nichts.",
        &[
            "Das gilt bis zum 31.01.",
            "Bei Auftrag sparen Sie.",
            "Stand 01.12.2026.",
            "Neu ist nichts.",
        ],
    );
    splits(
        "Vom 24.12. bis 2.1. geschlossen.",
        &["Vom 24.12. bis 2.1. geschlossen."],
    );
}

#[test]
fn a_wrapped_line_of_plain_text_stays_in_its_sentence() {
    let mail = from_plain("Der Termin am Montag\nfällt leider aus, neu ist der\n1. März. Gruß");
    let text = mail.paragraphs()[0].text();

    splits(
        &text,
        &[
            "Der Termin am Montag\nfällt leider aus, neu ist der\n1. März.",
            "Gruß",
        ],
    );
}

#[test]
fn empty_lines_and_typed_lists_end_sentences() {
    splits(
        "Bitte mitbringen:\n- Ausweis\n* Foto\n1. Vertrag\n2) Vollmacht\n \nDanke",
        &[
            "Bitte mitbringen:",
            "- Ausweis",
            "* Foto",
            "1. Vertrag",
            "2) Vollmacht",
            "Danke",
        ],
    );
}

#[test]
fn entries_of_a_list_and_cells_of_a_table_stand_on_their_own() {
    assert_eq!(
        of_html("<p>Mitbringen:</p><ul><li>den Ausweis</li><li>ein Foto</li></ul>"),
        ["Mitbringen:", "den Ausweis", "ein Foto"]
    );
    assert_eq!(
        of_html("<table><tr><td>Betrag</td><td>62,40 EUR</td></tr></table>"),
        ["Betrag", "62,40 EUR"]
    );
}
