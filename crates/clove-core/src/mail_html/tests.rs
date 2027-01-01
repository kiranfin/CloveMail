use std::{
    fmt::Write as _,
    time::{Duration, Instant},
};

use super::*;

macro_rules! fixture {
    ($name:literal) => {
        include_str!(concat!("../../tests/fixtures/mail/", $name, ".html"))
    };
}

fn assert_in_order(text: &str, expected: &[&str]) {
    let mut rest = text;
    for part in expected {
        let Some(at) = rest.find(part) else {
            panic!("{part:?} is missing or out of order in {text:?}");
        };
        rest = &rest[at + part.len()..];
    }
}

#[test]
fn a_newsletter_keeps_its_words_in_order_and_hides_the_preview_line() {
    let mail = parse(fixture!("01-shop"));
    let text = mail.text();

    assert_in_order(
        &text,
        &[
            "Nordwind Outdoor",
            "Winter sale starts today",
            "30 percent off",
            "Fjell jacket",
            "View jacket",
            "Trail boots",
            "Shop the sale",
            "Unsubscribe",
            "Help",
        ],
    );
    assert!(!text.contains("Hidden preview"));
    assert!(!text.contains("color:red"));
    // The tracking pixel is not even counted as a picture.
    assert_eq!(mail.remote_pictures, 2);
    assert!(mail.complete);
}

fn widest(blocks: &[Block]) -> usize {
    let inner = |block: &Block| match block {
        Block::Table(table) => table.rows.iter().map(Vec::len).max().unwrap_or(0),
        Block::Frame(cell) => widest(&cell.blocks),
        _ => 0,
    };
    blocks.iter().map(inner).max().unwrap_or(0)
}

#[test]
fn layouts_of_several_columns_stay_side_by_side() {
    let mail = parse(fixture!("03-columns"));

    assert_eq!(widest(&mail.blocks), 3);
    assert!(mail.text().contains("Night concert"));
}

#[test]
fn a_link_with_a_fill_is_a_button() {
    let mail = parse(r#"<a href="https://a.example" style="background:#123456">Go</a>"#);

    let [Block::Button(button)] = mail.blocks.as_slice() else {
        panic!("{:?}", mail.blocks);
    };
    assert_eq!(
        (button.label.as_str(), button.fill.text().as_str()),
        ("Go", "#123456")
    );
}

#[test]
fn only_the_web_and_addresses_can_be_linked_and_nothing_local_is_touched() {
    let mail = parse(fixture!("07-hostile-links"));
    let html = to_html(&mail);
    let text = mail.text();

    assert_in_order(
        &text,
        &["Visible line one.", "good link", "Visible line two."],
    );
    for unseen in ["script text", "iframe text", "object text", "password"] {
        assert!(!text.contains(unseen), "{unseen}");
    }
    assert!(!text.contains('\u{202e}'));
    let links: Vec<_> = html.match_indices("href=\"").collect();
    assert_eq!(links.len(), 1, "{html}");
    for unwanted in [
        "evil.example",
        "file:",
        "javascript:",
        "track.example",
        "secret",
    ] {
        assert!(
            !html.to_lowercase().contains(unwanted),
            "{unwanted}: {html}"
        );
    }
    assert_eq!(mail.remote_pictures, 1);
}

#[test]
fn pictures_of_the_mail_itself_are_told_from_remote_ones() {
    let mail = parse(fixture!("08-inline-pictures"));

    let sources: Vec<_> = mail
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Picture(picture) => Some(&picture.source),
            _ => None,
        })
        .collect();
    assert!(matches!(sources[0], PictureSource::Attached(id) if id == "pass@example"));
    assert!(matches!(sources[1], PictureSource::Inline(bytes) if bytes.starts_with(b"\x89PNG")));
    assert_eq!(mail.remote_pictures, 0);
}

fn depth(blocks: &[Block]) -> usize {
    let inner = |block: &Block| match block {
        Block::Frame(cell) => 1 + depth(&cell.blocks),
        _ => 0,
    };
    blocks.iter().map(inner).max().unwrap_or(0)
}

#[test]
fn wrapping_tables_and_boxes_are_taken_apart() {
    let mail = parse(fixture!("10-wrapped"));

    // Only the two boxes with a width remain.
    assert!(depth(&mail.blocks) <= 6, "{:?}", mail.blocks);
    assert!(mail.text().contains("Deeply wrapped"));
}

#[test]
fn every_fixture_is_read_completely() {
    for html in [
        fixture!("02-digest"),
        fixture!("04-receipt"),
        fixture!("05-dark"),
        fixture!("06-letter"),
        fixture!("09-broken"),
    ] {
        let mail = parse(html);
        assert!(mail.complete && !mail.blocks.is_empty());
    }
    let receipt = parse(fixture!("04-receipt")).text();
    assert_in_order(
        &receipt,
        &["Order 4711", "Fountain pen", "33,80 Euro", "here"],
    );
    let broken = parse(fixture!("09-broken")).text();
    assert_in_order(&broken, &["Unclosed cell", "another one", "bare ampersand"]);
}

#[test]
fn line_breaks_stay_and_white_space_collapses() {
    let mail = parse("<p>  one \n\t two<br>three  </p>");

    assert_eq!(mail.text(), "one two\nthree\n");
}

fn in_time(html: &str) -> Document {
    let start = Instant::now();
    let mail = parse(html);
    // Generous, tests run unoptimized and beside each other. The trial measures for real.
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
    mail
}

#[test]
fn nesting_without_end_comes_out_as_bare_text() {
    for tag in ["div", "span", "b", "table><tr><td"] {
        let html = format!("{}inside", format!("<{tag}>").repeat(100_000));

        let mail = in_time(&html);

        assert!(!mail.complete);
        assert_eq!(mail.text(), "inside\n");
    }
}

#[test]
fn a_huge_table_is_cut_off_and_says_so() {
    let html = format!(
        "<table>{}</table>",
        "<tr><td>a<p>b</p></td></tr>".repeat(20_000)
    );

    let mail = in_time(&html);

    assert!(!mail.complete);
}

#[test]
fn cells_count_too_so_that_a_bare_table_is_cut_off() {
    let html = format!(
        "<table>{}</table>",
        "<tr><td>a</td><td>b</td></tr>".repeat(50_000)
    );

    let mail = in_time(&html);

    assert!(!mail.complete);
    assert!(mail.text().len() < 40_000);
}

#[test]
fn the_words_of_missing_pictures_do_not_run_together() {
    let mail = parse(r#"<img src="file:///a" alt="one"><img src="x.png" alt="two">"#);

    assert_eq!(mail.text(), "one two\n");
}

#[test]
fn rubbish_does_not_crash() {
    for html in [
        "",
        "<",
        "<!--",
        "</td></td>",
        "<a href=>x",
        "&#0;\u{0}",
        "<img src=cid:>",
    ] {
        in_time(html);
    }
    in_time(&"<a".repeat(50_000));
    in_time(&format!("<p style=\"{}\">x</p>", "a:b;".repeat(50_000)));
}

/// End tags that close nothing must not make the nesting look shallow.
#[test]
fn stray_end_tags_and_self_closed_blocks_do_not_hide_the_depth() {
    for piece in [
        "<div></x>",
        "<div/>",
        "<div><!--</div>-->",
        "<span><div></span>",
    ] {
        let html = format!("{}word", piece.repeat(20_000));

        let mail = parse(&html);

        assert!(!mail.complete, "{piece}");
        assert!(mail.text().contains("word"), "{piece}");
    }
}

#[test]
fn a_tag_with_attributes_without_end_is_given_up_in_time() {
    let mut attributes = String::new();
    for at in 0..400_000 {
        write!(attributes, " a{at}").unwrap();
    }
    let started = Instant::now();

    let mail = parse(&format!("<p{attributes}>word</p>"));

    assert!(!mail.complete);
    assert!(started.elapsed() < Duration::from_secs(20));
}

#[test]
fn text_links_and_picture_words_have_a_limit() {
    let long = parse(&"<p>wordwordwordword</p>".repeat(20_000));
    assert!(!long.complete);
    assert!(long.text().len() < 250_000);

    let link = format!("https://a.example/{}", "x".repeat(10_000));
    let mail = parse(&format!("<a href=\"{link}\">y</a>"));
    assert_eq!(mail.links(), []);

    let alt = parse(&format!("<img src=cid:a alt=\"{}\">", "z".repeat(5000)));
    assert_eq!(alt.text().trim().len(), 1000);
}
