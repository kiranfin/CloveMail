//! The HTML of a written mail, made from its Markdown.

use pulldown_cmark::{CowStr, Event, LinkType, Parser, Tag, TagEnd, html};

/// Link targets that may leave with a mail.
const SCHEMES: &[&str] = &["http://", "https://", "mailto:"];

/// A line of only `-` or `=` would turn the line above into a heading, which the signature
/// mark `-- ` must never do, also not in a quoted mail. An empty line in between stops that.
fn without_underlined_headings(text: &str) -> String {
    let mut safe = String::with_capacity(text.len());
    for line in text.lines() {
        let quote = line.len() - line.trim_start_matches(['>', ' ']).len();
        let mark = line[quote..].trim();
        let underline =
            !mark.is_empty() && (mark.chars().all(|c| c == '-') || mark.chars().all(|c| c == '='));
        if underline {
            safe.push_str(line[..quote].trim_end());
            safe.push('\n');
        }
        safe.push_str(line);
        safe.push('\n');
    }
    safe
}

fn may_leave(kind: LinkType, target: &str) -> bool {
    let target = target.to_ascii_lowercase();
    kind == LinkType::Email || SCHEMES.iter().any(|scheme| target.starts_with(scheme))
}

/// Turns what must not go out into plain words: raw HTML becomes visible text, pictures
/// and links with other targets keep only their words.
#[derive(Default)]
struct Filter {
    /// For each open link or picture, whether it is kept.
    open: Vec<bool>,
}

impl Filter {
    fn pass<'a>(&mut self, event: Event<'a>) -> Option<Event<'a>> {
        match event {
            Event::Html(raw) | Event::InlineHtml(raw) => Some(Event::Text(raw)),
            Event::SoftBreak => Some(Event::HardBreak),
            Event::Start(Tag::HtmlBlock) => Some(Event::Start(Tag::Paragraph)),
            Event::End(TagEnd::HtmlBlock) => Some(Event::End(TagEnd::Paragraph)),
            Event::Start(Tag::Link {
                link_type,
                ref dest_url,
                ..
            }) => {
                let kept = may_leave(link_type, dest_url);
                self.open.push(kept);
                kept.then_some(event)
            }
            Event::Start(Tag::Image { .. }) => {
                self.open.push(false);
                None
            }
            Event::End(TagEnd::Link | TagEnd::Image) => {
                self.open.pop().unwrap_or_default().then_some(event)
            }
            other => Some(other),
        }
    }
}

/// Raw HTML arrives line by line and would otherwise run together into one line.
fn keeping_lines(event: Event<'_>) -> Vec<Event<'_>> {
    let Event::Html(raw) = event else {
        return vec![event];
    };
    let line = raw.trim_end_matches(['\r', '\n']);
    if line.len() == raw.len() {
        return vec![Event::Html(raw)];
    }
    let line = CowStr::from(line.to_owned());
    vec![Event::Html(line), Event::HardBreak]
}

fn is_plain(event: &Event<'_>) -> bool {
    matches!(
        event,
        Event::Start(Tag::Paragraph)
            | Event::End(TagEnd::Paragraph)
            | Event::Text(_)
            | Event::SoftBreak
            | Event::HardBreak
    )
}

/// The HTML part of a mail, or `None` if nothing in it is formatted, so that it goes out as
/// plain text only.
#[must_use]
pub fn to_html(text: &str) -> Option<String> {
    let text = without_underlined_headings(text);
    if Parser::new(&text).all(|event| is_plain(&event)) {
        return None;
    }
    let mut filter = Filter::default();
    let events = Parser::new(&text)
        .flat_map(keeping_lines)
        .filter_map(|event| filter.pass(event));
    let mut out = String::new();
    html::push_html(&mut out, events);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn html_of(text: &str) -> String {
        to_html(text).unwrap()
    }

    #[test]
    fn a_text_without_formatting_stays_plain() {
        assert_eq!(
            to_html("Hallo Jo,\nbis morgen.\n\nViele Grüße\n-- \nKim"),
            None
        );
    }

    #[test]
    fn marks_become_html_and_lines_stay_apart() {
        let html = html_of("**Hi** *you*\nnext\n\n- one\n\n> old");

        for part in [
            "<strong>Hi</strong>",
            "<em>you</em><br />",
            "<li>",
            "<blockquote>",
        ] {
            assert!(html.contains(part), "{part} in {html}");
        }
    }

    #[test]
    fn the_signature_mark_makes_no_heading() {
        let html = html_of("**Hi**\nKim\n-- \nStreet 1");

        assert!(!html.contains("<h2"), "{html}");
    }

    #[test]
    fn a_quoted_signature_makes_no_heading() {
        let html = html_of("Jo wrote:\n> Kim\n> -- \n> Street 1\n>> Max\n>> ===");

        assert!(!html.contains("<h"), "{html}");
        assert_eq!(html.matches("<blockquote>").count(), 2, "{html}");
    }

    #[test]
    fn raw_html_is_shown_as_text() {
        let html = html_of("**a** <img src=x>\n\n<script>\nalert(1)\n</script>");

        assert!(
            !html.contains("<img") && !html.contains("<script"),
            "{html}"
        );
        assert!(html.contains("&lt;script&gt;<br />"), "{html}");
    }

    #[test]
    fn only_web_and_mail_links_leave_and_no_pictures() {
        let html = html_of(
            "[a](javascript:alert(1)) [b](file:///c) [c](https://example.org) \
             <jo@example.org> ![d](https://example.org/p.png)",
        );

        assert!(
            !html.contains("javascript") && !html.contains("file:"),
            "{html}"
        );
        assert!(!html.contains("<img") && !html.contains("p.png"), "{html}");
        assert!(html.contains("href=\"https://example.org\""), "{html}");
        assert!(html.contains("href=\"mailto:jo@example.org\""), "{html}");
        assert_eq!(html.matches("</a>").count(), 2, "{html}");
    }
}
