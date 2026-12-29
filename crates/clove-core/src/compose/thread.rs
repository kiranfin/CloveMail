//! The headers that keep an answer in its conversation.

/// Ids kept after the first one, so that the header of a long exchange stays short.
const LAST: usize = 10;

/// `In-Reply-To` and `References` of an answer.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Thread {
    /// The mail that is answered.
    pub in_reply_to: Option<String>,
    /// The conversation so far, oldest first.
    pub references: Vec<String>,
}

/// An id that can stand in a header as it is. Ids are written by strangers, and one with a
/// space or a line break could smuggle in more than an id.
fn usable(id: &str) -> bool {
    !id.is_empty() && !id.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// The headers for an answer to a mail with these ids.
#[must_use]
pub fn reply_thread(
    message_id: Option<&str>,
    in_reply_to: Option<&str>,
    references: &[String],
) -> Thread {
    let message_id = message_id.filter(|id| usable(id));
    let mut all: Vec<String> = references.iter().filter(|id| usable(id)).cloned().collect();
    if all.is_empty() {
        all.extend(in_reply_to.filter(|id| usable(id)).map(str::to_owned));
    }
    all.extend(message_id.map(str::to_owned));
    if all.len() > LAST + 1 {
        all.drain(1..all.len() - LAST);
    }
    Thread {
        in_reply_to: message_id.map(str::to_owned),
        references: all,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(count: usize) -> Vec<String> {
        (0..count).map(|n| format!("<{n}@x>")).collect()
    }

    #[test]
    fn an_answer_adds_the_mail_to_its_conversation() {
        let thread = reply_thread(Some("<b@x>"), Some("<a@x>"), &[]);

        assert_eq!(thread.in_reply_to.as_deref(), Some("<b@x>"));
        assert_eq!(thread.references, ["<a@x>", "<b@x>"]);
    }

    #[test]
    fn a_long_conversation_keeps_the_first_and_the_last_ten() {
        let thread = reply_thread(Some("<new@x>"), None, &ids(30));

        assert_eq!(thread.references.len(), 11);
        assert_eq!(thread.references[0], "<0@x>");
        assert_eq!(thread.references[1], "<21@x>");
        assert_eq!(thread.references[10], "<new@x>");
    }

    #[test]
    fn an_id_cannot_bring_a_header_along() {
        let hostile = ["<a@x>\r\nBcc: thief@evil.example".to_owned()];

        let thread = reply_thread(Some("<b @x>"), None, &hostile);

        assert!(thread.in_reply_to.is_none() && thread.references.is_empty());
    }
}
