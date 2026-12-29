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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_is_marked_and_older_quotes_nest() {
        let quote = quoted("Jo wrote:", "Hello\r\n\r\n> earlier\n\n");

        assert_eq!(quote, "Jo wrote:\n> Hello\n>\n>> earlier\n");
    }
}
