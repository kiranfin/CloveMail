//! What is worth asking before a mail goes out. Nothing else is asked.

/// A reason to ask "send anyway?".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Question {
    /// The subject is empty.
    NoSubject,
    /// The text speaks of an attachment and there is none.
    MissingAttachment,
}

/// How words that announce a file begin, in German and English.
const ANNOUNCING: &[&str] = &[
    "anhang",
    "anhäng",
    "angehäng",
    "anbei",
    "beigefüg",
    "beiliegend",
    "attach",
    "enclosed",
];

/// Whether the user's own words speak of an attachment. Quoted lines and the signature say
/// nothing about this mail.
fn announces_a_file(text: &str) -> bool {
    text.lines()
        .take_while(|line| line.trim_end() != "--")
        .filter(|line| !line.trim_start().starts_with('>'))
        .flat_map(|line| line.split(|c: char| !c.is_alphabetic()))
        .map(str::to_lowercase)
        .any(|word| ANNOUNCING.iter().any(|start| word.starts_with(start)))
}

/// What to ask about a mail with this subject, text and number of files.
#[must_use]
pub fn questions(subject: &str, text: &str, files: usize) -> Vec<Question> {
    let mut questions = Vec::new();
    if subject.trim().is_empty() {
        questions.push(Question::NoSubject);
    }
    if files == 0 && announces_a_file(text) {
        questions.push(Question::MissingAttachment);
    }
    questions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_subject_and_a_missing_file_are_noticed() {
        assert_eq!(
            questions("  ", "Anbei die Rechnung.", 0),
            [Question::NoSubject, Question::MissingAttachment]
        );
        for text in ["Siehe Anhang", "Ich habe es angehängt", "See attached."] {
            assert_eq!(
                questions("Hi", text, 0),
                [Question::MissingAttachment],
                "{text}"
            );
        }
    }

    #[test]
    fn nothing_is_asked_without_reason() {
        let signed = "Bis morgen\n> see attached\n-- \nAttachments Ltd";

        assert_eq!(questions("Hi", "Anbei die Rechnung.", 1), []);
        assert_eq!(questions("Hi", signed, 0), []);
    }
}
