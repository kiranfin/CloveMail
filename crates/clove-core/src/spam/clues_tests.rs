//! What is taken from a mail, also from one made to mislead.

use super::*;
use crate::mail::Mailbox;

fn mail() -> Envelope {
    Envelope {
        from: Mailbox::new("Desk", "desk@Mail.Example.org"),
        subject: "Your PRIZE, 2026 to go".to_owned(),
        ..Envelope::default()
    }
}

fn html(html: &str) -> Body {
    Body {
        html: Some(html.to_owned()),
        ..Body::default()
    }
}

fn has(body: &Body, clue: &str) -> bool {
    Clues::of(&mail(), Some(body)).iter().any(|one| one == clue)
}

#[test]
fn the_header_gives_its_words_and_the_domain_of_the_sender() {
    let mut envelope = mail();
    envelope.checks = Checks::Failed;

    let clues = Clues::of(&envelope, None);

    let found: Vec<_> = clues.iter().collect();
    let expected = [
        "checks:failed",
        "from:mail.example.org",
        "subject:prize",
        "subject:your",
    ];
    assert_eq!(found, expected);
}

#[test]
fn words_of_the_text_are_taken_once_without_the_short_and_the_numbers() {
    let body = Body {
        text: Some("Win win WIN a 1000000 now: Gewinn für Sie".to_owned()),
        ..Body::default()
    };

    let clues = Clues::of(&Envelope::default(), Some(&body));

    let found: Vec<_> = clues.iter().collect();
    assert_eq!(found, ["für", "gewinn", "now", "sie", "win"]);
}

#[test]
fn a_link_that_names_another_place_than_it_leads_to_is_a_clue() {
    let misleading = [
        r#"<a href="https://evil.example.net/x">www.bank.example.org</a>"#,
        r#"<a href="https://bank.example.org.evil.net/">bank.example.org</a>"#,
        r#"<a href="https://bank.example.org@evil.net/">https://bank.example.org</a>"#,
    ];
    let honest = [
        r#"<a href="https://shop.example.org/x">example.org</a>"#,
        r#"<a href="https://www.example.org/x">https://example.org/x</a>"#,
        r#"<a href="https://click.example.net/">Read more at example.org today</a>"#,
        r#"<a href="mailto:a@example.org">a@example.org</a>"#,
        r#"<a href="https://example.net/">version 2.0</a>"#,
    ];

    for source in misleading {
        assert!(has(&html(source), MISLEADING), "{source}");
    }
    for source in honest {
        assert!(!has(&html(source), MISLEADING), "{source}");
    }
}

#[test]
fn links_are_counted_in_html_and_in_plain_text() {
    let many = r#"<a href="https://example.org/">here</a> "#.repeat(10);
    let plain = Body {
        text: Some("see https://example.org".to_owned()),
        ..Body::default()
    };

    assert!(has(&html(&many), MANY));
    assert!(has(&plain, SOME));
    assert!(!has(&html("no link"), SOME));
}

#[test]
fn a_mail_that_is_only_one_picture_is_a_clue() {
    let picture =
        r#"<img src="https://example.org/a.png" alt="Buy the whole lot right now today">"#;
    let text = "A long enough text about the picture that follows here. ".repeat(2);

    assert!(has(&html(picture), ONE_PICTURE));
    assert!(!has(&html(&format!("<p>{text}</p>{picture}")), ONE_PICTURE));
}

#[test]
fn a_huge_mail_gives_a_bounded_number_of_clues_and_debug_says_none() {
    let words: Vec<String> = (0..10_000).map(|n| format!("secret{n}")).collect();
    let body = Body {
        text: Some(words.join(" ")),
        ..Body::default()
    };

    let clues = Clues::of(&mail(), Some(&body));

    assert_eq!(clues.iter().count(), MOST);
    assert!(!format!("{clues:?}").contains("secret"));
}
