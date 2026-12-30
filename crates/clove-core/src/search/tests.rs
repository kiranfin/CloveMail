use super::*;

fn words(typed: &str) -> Vec<(Field, String)> {
    let terms = SearchQuery::parse(typed).terms;
    terms.into_iter().map(|t| (t.field, t.text)).collect()
}

fn expression(typed: &str) -> Option<String> {
    SearchQuery::parse(typed).match_expression()
}

#[test]
fn filters_are_read_in_german_and_english() {
    let german = SearchQuery::parse(
        "von:anna an:jo betreff:rechnung hat:anhang ist:ungelesen ordner:reisen \
         nach:2026-01 vor:2026-03-15",
    );
    let english = SearchQuery::parse(
        "FROM:anna to:jo Subject:rechnung has:attachment is:unread folder:reisen \
         after:2026-01 before:2026-03-15",
    );

    assert_eq!(german, english);
    assert!(german.attachment && german.unread);
    assert_eq!(german.folder.as_deref(), Some("reisen"));
    assert_eq!(german.from_day, Day::parse("2026-01-01"));
    assert_eq!(german.before_day, Day::parse("2026-03-15"));
    assert_eq!(
        german.match_expression().as_deref(),
        Some(r#"sender : "anna"* AND recipients : "jo"* AND subject : "rechnung"*"#)
    );
}

#[test]
fn quotes_keep_words_together() {
    assert_eq!(
        words(r#"betreff:"neue rechnung" "von:anna"  "offen"#),
        [
            (Field::Subject, "neue rechnung".to_owned()),
            (Field::Anywhere, "von:anna".to_owned()),
            (Field::Anywhere, "offen".to_owned()),
        ]
    );
}

#[test]
fn what_is_no_filter_is_searched_as_words() {
    for typed in ["nach:gestern", "hat:hund", "https://example.org", "re:"] {
        assert_eq!(words(typed), [(Field::Anywhere, typed.to_owned())]);
    }
}

#[test]
fn a_filter_still_being_typed_asks_for_nothing() {
    for typed in ["", "   ", "von:", "ordner:", "nach:", "( * - \" :"] {
        assert!(SearchQuery::parse(typed).is_empty(), "{typed}");
    }
}

#[test]
fn nothing_typed_becomes_syntax_of_the_index() {
    assert_eq!(expression("a AND b*").as_deref(), {
        Some(r#""a"* AND "AND"* AND "b*"*"#)
    });
    assert_eq!(expression("NEAR(x y)").as_deref(), {
        Some(r#""NEAR(x"* AND "y)"*"#)
    });
    let quote = Term {
        field: Field::Anywhere,
        text: "a\"b".to_owned(),
    };
    assert_eq!(phrase(&quote), r#""a""b"*"#);
    assert_eq!(expression("a\0b").as_deref(), Some(r#""a"* AND "b"*"#));
}

#[test]
fn very_long_input_is_cut() {
    let many = SearchQuery::parse(&"wort ".repeat(10_000));
    let one = SearchQuery::parse(&"ü".repeat(10_000));

    assert_eq!(many.terms.len(), 32);
    assert_eq!(one.terms[0].text.chars().count(), 1000);
}

#[test]
fn debug_output_says_nothing_of_what_was_searched() {
    let query = SearchQuery::parse("geheim ordner:geheim");

    let written = format!("{query:?} {:?}", query.terms);

    assert!(!written.contains("geheim"), "{written}");
}

#[test]
fn a_filter_typed_to_the_end_becomes_a_chip_and_leaves_the_text() {
    let (chips, rest) = SearchQuery::take_chips("verona hat:anhang von:\"anna keller\" nach:2026");

    assert_eq!(
        chips,
        [Chip::Attachment, Chip::Sender("anna keller".to_owned())]
    );
    assert_eq!(rest, "verona nach:2026");
}

#[test]
fn what_is_still_typed_or_is_no_filter_stays_in_the_text() {
    for typed in [
        "von:anna",
        "von: ",
        "nach:gestern ",
        "betreff:\"neue rechnung",
        "a b ",
    ] {
        let (chips, rest) = SearchQuery::take_chips(typed);

        assert!(chips.is_empty(), "{typed}");
        assert_eq!(rest, typed);
    }
}

#[test]
fn chips_and_typed_words_make_one_query() {
    let chips = [Chip::Unread, Chip::Recipients("jo".to_owned())];

    let query = SearchQuery::with_chips("verona", &chips);

    assert_eq!(query, SearchQuery::parse("verona ist:ungelesen an:jo"));
}
