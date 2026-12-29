//! A mail without HTML, as the same blocks: lines as they are, addresses as links and the
//! quoted lines of earlier mails set apart.

use super::{Block, Document, Marks, Paragraph, Span};
use crate::shown_line;

/// Longest text that is read, so that drawing stays quick.
const MAX_LENGTH: usize = 200_000;
/// Lines of one paragraph at most, as a paragraph is laid out as a whole.
const MAX_LINES: usize = 40;
/// Deeper quoting than this stays on one level, so that the blocks cannot nest without end.
const MAX_QUOTES: usize = 8;
/// How a link may start.
const SCHEMES: [&str; 3] = ["https://", "http://", "mailto:"];

/// Reads the plain text of a mail.
#[must_use]
pub fn from_plain(text: &str) -> Document {
    let mut end = text.len().min(MAX_LENGTH);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let lines: Vec<(usize, &str)> = text[..end].lines().map(quoted).collect();
    Document {
        blocks: blocks(&lines, 0),
        remote_pictures: 0,
        complete: end == text.len(),
    }
}

/// How often a line is quoted, and what it says.
fn quoted(line: &str) -> (usize, &str) {
    let (mut depth, mut rest) = (0, line);
    while depth < MAX_QUOTES {
        let Some(inner) = rest.strip_prefix('>') else {
            break;
        };
        rest = inner.strip_prefix(' ').unwrap_or(inner);
        depth += 1;
    }
    (depth, rest)
}

/// The blocks of lines that are quoted at least `depth` times.
fn blocks(lines: &[(usize, &str)], depth: usize) -> Vec<Block> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let deeper = lines[at].0 > depth;
        let same = lines[at..].iter().take_while(|l| (l.0 > depth) == deeper);
        let run = &lines[at..at + same.count()];
        if deeper {
            found.push(Block::Quote(blocks(run, depth + 1)));
        } else {
            paragraphs(run, &mut found);
        }
        at += run.len();
    }
    found
}

/// Empty lines part paragraphs.
fn paragraphs(lines: &[(usize, &str)], found: &mut Vec<Block>) {
    let parts = lines.split(|(_, line)| line.trim().is_empty());
    for part in parts.flat_map(|part| part.chunks(MAX_LINES)) {
        let text: Vec<_> = part
            .iter()
            .map(|(_, line)| shown_line(&line.replace('\t', "    ")).into_owned())
            .collect();
        found.push(Block::Text(Paragraph {
            spans: spans(&text.join("\n")),
            ..Paragraph::default()
        }));
    }
}

fn span(text: &str, link: Option<&str>) -> Span {
    Span {
        text: text.to_owned(),
        marks: Marks {
            link: link.map(str::to_owned),
            ..Marks::default()
        },
    }
}

/// Where the next address starts, if one does.
fn next_link(text: &str) -> Option<usize> {
    let lower = text.to_ascii_lowercase();
    let starts = SCHEMES.iter().filter_map(|scheme| lower.find(scheme));
    starts.min()
}

/// The address at the start of `text`, without the punctuation of the sentence around it.
fn address(text: &str) -> &str {
    let end = text
        .find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"' | '\u{fffd}'))
        .unwrap_or(text.len());
    text[..end].trim_end_matches(['.', ',', ';', ':', '!', '?', ')', ']', '\''])
}

fn spans(text: &str) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut rest = text;
    while let Some(start) = next_link(rest) {
        let link = address(&rest[start..]);
        let named = SCHEMES.iter().all(|s| !link.eq_ignore_ascii_case(s));
        if start > 0 {
            spans.push(span(&rest[..start], None));
        }
        spans.push(span(link, named.then_some(link)));
        rest = &rest[start + link.len()..];
    }
    if !rest.is_empty() {
        spans.push(span(rest, None));
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    fn links(document: &Document) -> Vec<String> {
        let spans = document.blocks.iter().flat_map(|block| match block {
            Block::Text(paragraph) => paragraph.spans.clone(),
            _ => Vec::new(),
        });
        spans.filter_map(|span| span.marks.link).collect()
    }

    #[test]
    fn lines_and_paragraphs_stay_as_they_were_written() {
        let document = from_plain("Hallo,\r\nzweite Zeile\r\n\r\nGruß");

        assert_eq!(document.text(), "Hallo,\nzweite Zeile\nGruß\n");
        assert_eq!(document.blocks.len(), 2);
        assert!(document.complete);
    }

    #[test]
    fn only_web_and_mail_addresses_become_links() {
        let document = from_plain(
            "Siehe (https://a.example/x?y=1). Oder <mailto:jo@example.org>, \
             nicht file:///c:/x, javascript:alert(1) oder https:// allein.",
        );

        assert_eq!(
            links(&document),
            ["https://a.example/x?y=1", "mailto:jo@example.org"]
        );
    }

    #[test]
    fn quoted_lines_are_set_apart_and_hostile_quoting_stays_flat() {
        let document = from_plain("Neu\n> alt\n>> älter\n");
        let [Block::Text(_), Block::Quote(inner)] = document.blocks.as_slice() else {
            panic!("{document:?}");
        };
        assert!(matches!(
            inner.as_slice(),
            [Block::Text(_), Block::Quote(_)]
        ));

        let deep = from_plain(&format!("{}x", ">".repeat(100_000)));
        assert!(deep.text().ends_with("x\n"));
    }

    #[test]
    fn a_text_without_end_is_cut_and_says_so() {
        let document = from_plain(&"wörter und noch mehr\n".repeat(50_000));

        assert!(!document.complete);
        assert!(document.text().len() <= MAX_LENGTH + 100);
    }
}
