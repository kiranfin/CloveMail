//! The earlier mail below an answer.

/// `original` as a plain text quote under `intro`, the line that says who wrote it when.
#[must_use]
pub fn quoted(intro: &str, original: &str) -> String {
    let mut quote = format!("{intro}\n");
    for line in original.trim_end().lines() {
        quote.push('>');
        if !line.is_empty() && !line.starts_with('>') {
            quote.push(' ');
        }
        quote.push_str(line);
        quote.push('\n');
    }
    quote
}

/// `text` without the quote at its end and the line that introduces it. `None` if it does
/// not end in one, so that nothing the user wrote is taken for a quote.
#[must_use]
pub fn without_quote(text: &str) -> Option<&str> {
    let mut rest = text.trim_end();
    let mut quoted = false;
    loop {
        let start = rest.rfind('\n').map_or(0, |at| at + 1);
        let line = &rest[start..];
        if line.starts_with('>') {
            quoted = true;
            rest = rest[..start].trim_end_matches(['\r', '\n']);
            continue;
        }
        let introduced = quoted && line.trim_end().ends_with(':');
        return introduced.then(|| rest[..start].trim_end());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_is_marked_and_older_quotes_nest() {
        let quote = quoted("Jo wrote:", "Hello\r\n\r\n> earlier\n\n");

        assert_eq!(quote, "Jo wrote:\n> Hello\n>\n>> earlier\n");
    }

    #[test]
    fn the_quote_at_the_end_comes_off_with_its_intro() {
        let answer = format!("Fine!\n\n{}", quoted("Jo wrote:", "a\n\nb"));

        assert_eq!(without_quote(&answer), Some("Fine!"));
        assert_eq!(without_quote("\n\nJo wrote:\n> a\n"), Some(""));
        for own in ["Fine!", "> a\n> b", "Look\n> a", "Jo wrote:\n> a\nbelow"] {
            assert_eq!(without_quote(own), None, "{own}");
        }
    }
}
