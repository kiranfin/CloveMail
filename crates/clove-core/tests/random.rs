//! Random input for everything that reads data from outside. Each test says that nothing
//! crashes and that what comes out stays within its limits.

use clove_core::{
    compose,
    dates::deadline,
    mail::{
        Checks, EmailAddress, LinkTarget, Mailbox, clean_name, clean_subject, decode_folder_name,
        decoded_pixels, encode_folder_name, preview, safe_file_name,
    },
    mail_html::{self, Block},
    release::{Release, checksum_of, release_notes},
    search::SearchQuery,
    shown_line, shown_text,
};
use jiff::civil::date;
use proptest::{collection::vec, prelude::*, sample::select};

/// Pieces that mails are made of, whole and broken.
const HTML: &[&str] = &[
    "<div>",
    "</div>",
    "<div/>",
    "<span>",
    "</span>",
    "</x>",
    "<p>",
    "<br>",
    "<table>",
    "<tr>",
    "<td>",
    "</table>",
    "<ul>",
    "<li>",
    "<blockquote>",
    "<pre>",
    "<h1>",
    "<b>",
    "<font>",
    "<a href=\"https://a.example/x\">",
    "<a href=javascript:x style=background:#fff>",
    "</a>",
    "<img src=\"data:image/png;base64,iVBOR\">",
    "<img src=cid:a alt=y width=99999>",
    "<img src=https://a.example/p.gif>",
    "<style>",
    "</style>",
    ".a .b{",
    "td.a{padding:9px 1px;border:2px solid #ccc;margin:0 auto;max-width:10px}",
    "}",
    "{",
    "@media x",
    "/*",
    " class=a",
    "<td colspan=999 cellpadding=999>",
    "<script>",
    "<svg>",
    "<math>",
    "<template>",
    "<form>",
    "<select>",
    "<!--",
    "-->",
    "<![CDATA[",
    "<!DOCTYPE>",
    "<",
    ">",
    "\"",
    "'",
    "=",
    " style=\"color:rgb(1,2,3);width:200%;padding:9px\"",
    "&amp;",
    "&#x202e;",
    "\u{202e}",
    "\0",
    "\r\n",
    " ",
    "wort",
    "Zu\u{308}rich",
    "📁",
];

/// The first bytes of the kinds of pictures that are decoded.
const STARTS: &[&[u8]] = &[b"\x89PNG", b"\xff\xd8\xff", b"GIF89a", b"RIFF0000WEBPVP8X"];

fn soup(pieces: &'static [&'static str]) -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        4 => select(pieces).prop_map(str::to_owned),
        1 => any::<String>(),
    ];
    vec(piece, 0..60).prop_map(|parts| parts.concat())
}

/// How deep the blocks of a mail stand in each other.
fn depth(blocks: &[Block]) -> usize {
    let inner = blocks.iter().map(|block| match block {
        Block::List { items, .. } => items.iter().map(|item| depth(item)).max().unwrap_or(0),
        Block::Quote(blocks) => depth(blocks),
        Block::Table(table) => {
            let cells = table.rows.iter().flatten();
            cells.map(|cell| depth(&cell.blocks)).max().unwrap_or(0)
        }
        Block::Frame(cell) => depth(&cell.blocks),
        _ => 0,
    });
    inner.max().map_or(0, |deepest| deepest + 1)
}

/// The HTML without its style sheets. What stands in one is never more than CSS to a browser.
fn outside_sheets(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let mut pieces = lower.split("<style>");
    let first = pieces.next().unwrap_or_default().to_owned();
    pieces.fold(first, |rest, piece| {
        let after = piece.split_once("</style>").map_or("", |(_, after)| after);
        rest + after
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    #[test]
    fn the_html_of_a_mail_is_read_shown_and_written_again(html in soup(HTML)) {
        let document = mail_html::parse(&html);

        prop_assert!(depth(&document.blocks) <= 200);
        for (link, _) in document.links() {
            let lower = link.to_ascii_lowercase();
            prop_assert!(
                ["http://", "https://", "mailto:"].iter().any(|s| lower.starts_with(s)),
                "{}", link
            );
        }
        let simple = mail_html::simplified(&document);
        let again = mail_html::to_html(&simple);
        let _ = (mail_html::parse(&again), document.text(), document.remote_sources());
        let original = mail_html::original(&html, &[]);
        prop_assert!(!outside_sheets(&original).contains("<script"), "{}", original);
    }

    #[test]
    fn plain_text_becomes_blocks(text in soup(&[">", "> ", "\n", "\r", "https://", "mailto:", ".", " ", "x", "ß"])) {
        let document = mail_html::from_plain(&text);

        prop_assert!(depth(&document.blocks) <= 20);
    }

    #[test]
    fn names_subjects_and_file_names_come_out_clean(text in any::<String>()) {
        for line in [clean_subject(&text), clean_name(&text), preview(&text)] {
            prop_assert!(line.chars().count() <= 1000);
            prop_assert!(!line.chars().any(char::is_control));
        }
        let name = safe_file_name(&text);
        prop_assert!(!name.is_empty() && name.chars().count() <= 151);
        prop_assert!(!name.contains(['/', '\\', ':']) && !name.chars().any(char::is_control));
        prop_assert_eq!(shown_line(&text).len(), text.len());
        prop_assert_eq!(shown_text(&text).len(), text.len());
        let _ = (Mailbox::new(&text, &text), EmailAddress::parse(&text), Checks::read(&text));
    }

    #[test]
    fn folder_names_are_read_and_written(wire in "[ -~üß]{0,60}", name in any::<String>()) {
        let _ = decode_folder_name(&wire);

        prop_assert_eq!(decode_folder_name(&encode_folder_name(&name)), name);
    }

    #[test]
    fn anything_typed_into_the_search_is_a_query(
        typed in soup(&["von:", "nach:", "before:", "\"", " ", ":", "-", "2027", "1.1.", "a", "*", "(", "OR"]),
    ) {
        let query = SearchQuery::parse(&typed);

        let _ = (query.match_expression(), SearchQuery::take_chips(&typed));
    }

    #[test]
    fn dates_are_read_or_left_alone(
        text in soup(&["bis ", "by ", "am ", "31.", "02.", "99999", "2027", ". ", " Februar ", "Friday", "morgen", "."]),
        year in 1i16..9999,
    ) {
        let _ = deadline(&text, date(year, 12, 31));
    }

    #[test]
    fn written_text_never_becomes_raw_html(
        text in soup(&["<script>", "<img src=x>", "**", "_", "[a](", "javascript:x", ")", "![", "> ", "\n", "- ", "x"]),
    ) {
        let html = compose::to_html(&text).unwrap_or_default();

        prop_assert!(!html.contains("<script") && !html.contains("<img"));
        prop_assert!(!html.contains("href=\"javascript"));
    }

    #[test]
    fn links_and_picture_headers_can_be_anything(
        link in soup(&["https://", "http:", "@", "%", "%d0", "xn--", ".", "/", "\\", "а", "a", ":"]),
        mut picture in vec(any::<u8>(), 0..200),
        start in select(STARTS),
    ) {
        let _ = LinkTarget::of(&link);

        picture.splice(0..0, start.iter().copied());
        let _ = decoded_pixels(&picture);
    }

    #[test]
    fn a_release_answer_and_its_checksums_can_be_anything(
        tag in soup(&["v", "1", ".", "0", "-build.", "/", "..", "?", "#", " ", "99999999999999999999"]),
        sums in soup(&["0a", "  ", " ", "\n", "x.exe", "ß", "+"]),
    ) {
        let json = serde_json::json!({ "tag_name": tag, "body": sums }).to_string();
        if let Some(release) = Release::from_answer(json.as_bytes()) {
            let address = release.page();
            prop_assert!(!address.contains("..") && !address.contains(['?', '#', ' ']), "{}", address);
        }
        let _ = (Release::newest_of_list(sums.as_bytes()), checksum_of(&sums, "x.exe"));
    }

    #[test]
    fn release_notes_can_be_anything(
        text in soup(&["- ", "`", "[", "](", ")", "]", "\n", "\n\n", " ", "ß", "\u{202e}", "word"]),
    ) {
        for block in release_notes(&text) {
            for range in &block.code {
                prop_assert!(block.text.get(range.clone()).is_some());
            }
        }
    }
}
