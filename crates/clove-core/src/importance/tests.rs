//! One test for each sign.

use jiff::civil::date;

use super::{Choice, LoginCode, Reason, test_mail::mail};
use crate::mail::Checks;

const FRIEND: &str = "anna@example.net";

fn plain() -> super::test_mail::Mail {
    mail(FRIEND, "Hallo", "Schöne Grüße.")
}

#[test]
fn a_mail_without_signs_has_no_points() {
    let verdict = plain().verdict();

    assert_eq!((verdict.points, verdict.important), (0, false));
    assert_eq!(verdict.leading(), None);
}

#[test]
fn a_star_decides() {
    let verdict = plain().starred().spam().chosen(Choice::Never).verdict();

    assert!(verdict.important);
    assert_eq!(verdict.reasons, [Reason::Starred]);
}

#[test]
fn an_always_important_sender_decides_even_over_the_spam_filter() {
    let verdict = plain().spam().chosen(Choice::Always).verdict();

    assert!(verdict.important);
    assert_eq!(verdict.leading(), Some(Reason::AlwaysImportant));
}

#[test]
fn a_never_important_sender_decides() {
    let verdict = plain().reply().known().chosen(Choice::Never).verdict();

    assert!(!verdict.important);
    assert_eq!(verdict.reasons, [Reason::NeverImportant]);
}

#[test]
fn spam_is_never_important() {
    let verdict = plain().reply().known().spam().verdict();

    assert!(!verdict.important);
    assert_eq!(verdict.reasons, [Reason::Spam]);
}

#[test]
fn a_reply_to_my_mail_is_enough_on_its_own() {
    let verdict = plain().reply().verdict();

    assert_eq!((verdict.points, verdict.important), (40, true));
    assert_eq!(verdict.leading(), Some(Reason::ReplyToMine));
}

#[test]
fn a_sender_i_wrote_to_counts() {
    let verdict = plain().known().verdict();

    assert_eq!(verdict.reasons, [Reason::KnownSender]);
    assert_eq!(verdict.points, 25);
}

#[test]
fn a_forged_sender_gains_nothing_from_being_known_or_chosen() {
    for checks in [Checks::Forged, Checks::Failed] {
        let forged = plain().known().checks(checks).chosen(Choice::Always);
        let verdict = forged.verdict();

        assert_eq!(verdict.points, 0, "{checks:?}");
        assert!(!verdict.important);
    }
}

#[test]
fn a_mail_only_to_me_counts() {
    assert_eq!(plain().only_me().verdict().reasons, [Reason::OnlyMe]);
}

#[test]
fn only_a_copy_counts_against() {
    let verdict = plain().copy_only().verdict();

    assert_eq!(verdict.reasons, [Reason::CopyOnly]);
    assert_eq!(verdict.points, -15);
}

#[test]
fn a_deadline_in_the_subject_or_the_first_lines_counts() {
    let day = date(2027, 1, 12);
    for one in [
        mail(FRIEND, "Abgabe bis 12.01.", "Gruß"),
        mail(FRIEND, "Hallo", "Bitte bis zum 12. Januar."),
    ] {
        assert_eq!(one.verdict().reasons, [Reason::Deadline(day)]);
    }
}

#[test]
fn a_question_to_the_reader_counts() {
    let asked = [
        "Kommst du mit?",
        "Could you send it?",
        "Haben Sie Zeit?",
        "Hast du um 3. und 4. Stock geschaut?",
    ];
    for text in asked {
        let verdict = mail(FRIEND, "Hallo", text).verdict();

        assert_eq!(verdict.reasons, [Reason::Question], "{text}");
    }
}

#[test]
fn a_question_to_nobody_or_in_a_quote_does_not_count() {
    for text in [
        "Was soll das?",
        "Ob sie kommt?",
        "> Kommst du?\nJa.",
        "Ja.\nAm 1. Mai schrieb Jo:\nKommst du?",
        "Ja.\n-- \nFragen? Ruf uns an, wenn du willst?",
    ] {
        assert_eq!(mail(FRIEND, "Hallo", text).verdict().reasons, [], "{text}");
    }
}

#[test]
fn urgency_adds_little_and_is_never_named() {
    let verdict = plain().urgent().verdict();

    assert_eq!(verdict.points, 5);
    assert_eq!(verdict.leading(), None);
}

#[test]
fn a_mailing_list_and_a_newsletter_count_against() {
    for one in [plain().list(), plain().bulk()] {
        let verdict = one.verdict();

        assert_eq!(verdict.reasons, [Reason::List]);
        assert_eq!(verdict.points, -40);
    }
}

#[test]
fn a_no_reply_sender_counts_against() {
    let verdict = mail("No-Reply@shop.example", "Hallo", "Danke.").verdict();

    assert_eq!(verdict.reasons, [Reason::NoReply]);
    assert_eq!(verdict.points, -20);
}

#[test]
fn the_heaviest_sign_is_named() {
    let verdict = plain().only_me().known().verdict();

    assert!(verdict.important);
    assert_eq!(verdict.leading(), Some(Reason::KnownSender));
}

#[test]
fn a_code_is_found_and_keeps_its_mail_off_the_list() {
    let cases = [
        ("Dein Anmeldecode", "482 913", "482913"),
        ("Hallo", "Your verification code is 7341.", "7341"),
        ("Sicherheit", "Dein Code:\n\n  829-114", "829114"),
        ("123456 ist dein Bestätigungscode", "", "123456"),
    ];
    for (subject, text, code) in cases {
        let verdict = mail(FRIEND, subject, text).reply().verdict();

        assert_eq!(verdict.code.as_ref().map(LoginCode::as_str), Some(code));
        assert!(!verdict.important);
    }
}

#[test]
fn a_code_shows_whatever_was_said_about_its_sender_unless_it_is_spam() {
    let code = || mail(FRIEND, "Dein Anmeldecode", "482 913");

    let never = code().chosen(Choice::Never).verdict();
    let starred = code().starred().verdict();

    assert!(never.code.is_some() && !never.important);
    assert!(starred.code.is_some() && starred.important);
    assert_eq!(code().spam().verdict().code, None);
}

#[test]
fn other_numbers_are_no_codes() {
    for text in [
        "Rechnung 482913",
        "Dein Rabatt Code 2026",
        "Gutschein code: 5000",
        "Der Code wurde 2026 geschrieben",
        "Ruf 0301234567890 an, der code folgt",
    ] {
        let verdict = mail(FRIEND, "Hallo", text).verdict();

        assert_eq!(verdict.code, None, "{text}");
    }
}

#[test]
fn debug_output_does_not_show_a_code() {
    let verdict = mail(FRIEND, "Code 482913", "").verdict();

    assert!(!format!("{verdict:?}").contains("482913"));
}
