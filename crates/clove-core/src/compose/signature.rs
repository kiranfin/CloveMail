//! The signature of a mail: below what is written, above what is quoted.

use super::without_quote;

/// The signature with the mark that programs know it by, after an empty line. Nothing for
/// an empty one.
fn block(signature: &str) -> String {
    let signature = signature.trim_end();
    if signature.is_empty() {
        String::new()
    } else {
        format!("\n\n-- \n{signature}")
    }
}

/// Where the block of `signature` stands as it was put there, followed by nothing or by a
/// new line.
fn place(text: &str, block: &str) -> Option<usize> {
    let at = text.rfind(block)?;
    let rest = &text[at + block.len()..];
    (rest.is_empty() || rest.starts_with('\n')).then_some(at)
}

/// `text` with the signature `new` in place of `old`. `None` if nothing is to change: both
/// are the same, or the user has changed the old one, which is theirs then.
#[must_use]
pub fn resigned(text: &str, old: &str, new: &str) -> Option<String> {
    let (old, new) = (block(old), block(new));
    if old == new {
        return None;
    }
    if !old.is_empty() {
        let at = place(text, &old)?;
        let rest = &text[at + old.len()..];
        return Some(format!("{}{new}{rest}", &text[..at]));
    }
    // Above the quote, if the text ends in one.
    let at = without_quote(text).map_or(text.len(), str::len);
    let (written, quote) = text.split_at(at);
    // The new lines before a quote are part of what separates it.
    let quote = if quote.is_empty() {
        String::new()
    } else {
        format!("\n\n{}", quote.trim_start_matches(['\r', '\n']))
    };
    Some(format!("{}{new}{quote}", written.trim_end()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stands_below_the_text_and_above_the_quote() {
        assert_eq!(resigned("", "", "Jo\n").as_deref(), Some("\n\n-- \nJo"));
        assert_eq!(
            resigned("\n\nMax wrote:\n> Hi\n", "", "Jo").as_deref(),
            Some("\n\n-- \nJo\n\nMax wrote:\n> Hi\n")
        );
    }

    #[test]
    fn another_sender_brings_their_own() {
        let text = "Hello\n\n-- \nJo\n\nMax wrote:\n> Hi\n";

        assert_eq!(
            resigned(text, "Jo", "Work").as_deref(),
            Some("Hello\n\n-- \nWork\n\nMax wrote:\n> Hi\n")
        );
        assert_eq!(
            resigned(text, "Jo", "").as_deref(),
            Some("Hello\n\nMax wrote:\n> Hi\n")
        );
    }

    #[test]
    fn a_signature_the_user_changed_is_left_alone() {
        assert_eq!(resigned("Hi\n\n-- \nJoe", "Jo", "Work"), None);
        assert_eq!(resigned("Hi", "Jo", "Work"), None);
        assert_eq!(resigned("Hi", "Jo", "Jo"), None);
    }
}
