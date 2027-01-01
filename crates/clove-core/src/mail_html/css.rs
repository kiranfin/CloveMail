//! The text of the style sheets of a mail, and how it falls apart into rules.

use markup5ever_rcdom::{Handle, NodeData};

use super::element::attribute;

/// Longest sheets of a mail that are read, all together, in bytes.
const MAX_SOURCE: usize = 256 * 1024;

/// The text of every `<style>` that is meant for the screen.
pub(super) fn sources(tree: &Handle) -> String {
    let mut css = String::new();
    let mut open = vec![tree.clone()];
    while let Some(node) = open.pop() {
        let children = node.children.borrow();
        let is_style =
            matches!(&node.data, NodeData::Element { name, .. } if &*name.local == "style");
        let media = attribute(&node, "media").unwrap_or_default();
        let for_screen = matches!(media.trim(), "" | "all" | "screen");
        if is_style && for_screen {
            for child in children.iter() {
                if let NodeData::Text { contents } = &child.data {
                    let text = contents.borrow();
                    if css.len() + text.len() <= MAX_SOURCE {
                        css.push_str(&text);
                        css.push('\n');
                    }
                }
            }
        } else {
            open.extend(children.iter().rev().cloned());
        }
    }
    css
}

pub(super) fn without_comments(css: &str) -> String {
    let mut kept = String::with_capacity(css.len());
    let mut rest = css;
    while let Some((before, after)) = rest.split_once("/*") {
        kept.push_str(before);
        kept.push(' ');
        rest = after.split_once("*/").map_or("", |(_, after)| after);
    }
    kept.push_str(rest);
    kept.replace("<!--", " ").replace("-->", " ")
}

/// Each selector list with its declarations. Rules that begin with `@` are skipped with all
/// that is in them.
pub(super) fn rules(css: &str) -> Vec<(&str, &str)> {
    let mut found = Vec::new();
    let (mut start, mut open, mut depth) = (0, 0, 0_usize);
    let mut quote = None;
    let mut escaped = false;
    for (at, c) in css.char_indices() {
        if let Some(mark) = quote {
            if (c == mark && !escaped) || c == '\n' {
                quote = None;
            }
            escaped = c == '\\' && !escaped;
            continue;
        }
        match c {
            '"' | '\'' => quote = Some(c),
            '{' => {
                if depth == 0 {
                    open = at;
                }
                depth += 1;
            }
            '}' if depth > 1 => depth -= 1,
            '}' => {
                if depth == 1 {
                    let selectors = css[start..open].trim();
                    if !selectors.starts_with('@') {
                        found.push((selectors, &css[open + 1..at]));
                    }
                }
                depth = 0;
                start = at + 1;
            }
            ';' if depth == 0 => start = at + 1,
            _ => {}
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_rules_comments_and_braces_in_quotes_are_left_out() {
        let css = without_comments(
            "@import url(x); /* .a{} */ @media (x) { .b { c: d } } \
             .c { content: \"}\"; color: red } <!-- d {} -->",
        );

        let found: Vec<&str> = rules(&css).iter().map(|(s, _)| *s).collect();

        assert_eq!(found, [".c", "d"]);
    }
}
