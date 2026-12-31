//! A rule as it is edited and saved.

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::mail::{AccountId, FolderId};

/// The version the definition of a rule is written with.
const VERSION: u32 = 1;

/// Which rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RuleId(pub i64);

/// Which part of a mail words are looked for in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Part {
    /// Name or address of the sender.
    Sender,
    /// Name or address of anyone it was sent to, copies included.
    Recipient,
    /// The subject.
    Subject,
    /// What a reader would see of the content.
    Text,
}

/// How words have to stand there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Compare {
    /// Anywhere in it.
    Contains,
    /// The whole of it.
    Is,
    /// At its end, such as a domain.
    EndsWith,
}

/// How many a mail was sent to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Addressed {
    /// To one of the user's addresses and nobody else.
    OnlyMe,
    /// To more than one.
    AmongMany,
}

/// One thing a mail has to be.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Condition {
    /// Words in a part of it. Letter case does not matter.
    Words {
        /// Where.
        part: Part,
        /// How.
        compare: Compare,
        /// What. Empty words match nothing.
        value: String,
    },
    /// It came through this mailing list, named by its `List-Id`.
    List(String),
    /// A file came with it.
    HasAttachment,
    /// It takes more than so many bytes.
    LargerThan(u64),
    /// How many it was sent to.
    Addressed(Addressed),
    /// The user has written to its sender.
    KnownSender,
}

impl Condition {
    /// Whether it can only be told once the content of a mail is loaded.
    #[must_use]
    pub const fn needs_content(&self) -> bool {
        matches!(
            self,
            Self::HasAttachment
                | Self::Words {
                    part: Part::Text,
                    ..
                }
        )
    }
}

impl fmt::Debug for Condition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Condition(..)")
    }
}

/// Whether one condition is enough.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Matching {
    /// All of them have to fit.
    #[default]
    All,
    /// One of them has to.
    Any,
}

/// The longest a rule can keep a mail in the trash before it is deleted, in days.
pub const MOST_KEEP_DAYS: u16 = 365;

/// What a rule does with a mail. Only [`Deed::TrashFor`] ever deletes one for good.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deed {
    /// Move it to a folder of the address.
    MoveTo(FolderId),
    /// Mark it as read.
    MarkRead,
    /// Mark it with a star.
    Star,
    /// Move it to the trash.
    Trash,
    /// Move it to the trash and delete it for good after so many days there, from 1 to
    /// [`MOST_KEEP_DAYS`].
    TrashFor(u16),
    /// Count it as important.
    Important,
    /// Count it as not important.
    NotImportant,
    /// Leave it to no further rule.
    Stop,
}

/// Why a saved rule cannot be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum RuleError {
    /// It was written by a newer Clove Mail, or is damaged.
    #[error("a rule that cannot be read")]
    Unreadable,
}

/// The sentence of a rule: if this, then that.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleDefinition {
    /// Whether all conditions have to fit.
    pub matching: Matching,
    /// What the mail has to be. A rule without any fits nothing.
    pub conditions: Vec<Condition>,
    /// What is done then.
    pub deeds: Vec<Deed>,
    /// The name of the folder it moves to, as it was when the rule was saved, so that a
    /// rule whose folder went can still say which one it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Saved<T> {
    version: u32,
    rule: T,
}

impl RuleDefinition {
    /// As it is saved, with the version of that form.
    #[must_use]
    pub fn to_json(&self) -> String {
        let saved = Saved {
            version: VERSION,
            rule: self,
        };
        // Writing fails only for maps with keys that are no text, and there are none.
        serde_json::to_string(&saved).unwrap_or_default()
    }

    /// Reads what [`Self::to_json`] wrote.
    ///
    /// # Errors
    ///
    /// If it is damaged or of a version this program does not know.
    pub fn from_json(json: &str) -> Result<Self, RuleError> {
        let saved: Saved<Self> = serde_json::from_str(json).map_err(|_| RuleError::Unreadable)?;
        if saved.version != VERSION {
            return Err(RuleError::Unreadable);
        }
        Ok(saved.rule)
    }
}

/// A rule of an address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    /// Which one.
    pub id: RuleId,
    /// Of which address.
    pub account: AccountId,
    /// Whether it runs.
    pub enabled: bool,
    /// What it says.
    pub definition: RuleDefinition,
}

impl Rule {
    /// Whether it moves to a folder that is not among `folders`. Such a rule pauses as a
    /// whole, so that it does not do half of what it says.
    #[must_use]
    pub fn is_broken(&self, folders: &[FolderId]) -> bool {
        let mut deeds = self.definition.deeds.iter();
        deeds.any(|deed| matches!(deed, Deed::MoveTo(to) if !folders.contains(to)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn definition() -> RuleDefinition {
        RuleDefinition {
            matching: Matching::Any,
            conditions: vec![Condition::Words {
                part: Part::Sender,
                compare: Compare::EndsWith,
                value: "@secret.example".to_owned(),
            }],
            deeds: vec![Deed::MoveTo(FolderId(3)), Deed::Stop],
            folder: Some("Secret".to_owned()),
        }
    }

    #[test]
    fn a_rule_is_saved_and_read_back() {
        let json = definition().to_json();

        assert!(json.contains("\"version\":1"), "{json}");
        assert_eq!(RuleDefinition::from_json(&json), Ok(definition()));
    }

    #[test]
    fn another_version_and_rubbish_are_refused() {
        let newer = definition()
            .to_json()
            .replace("\"version\":1", "\"version\":2");

        for json in [newer.as_str(), "", "{}", "no rule"] {
            assert_eq!(
                RuleDefinition::from_json(json),
                Err(RuleError::Unreadable),
                "{json}"
            );
        }
    }

    #[test]
    fn debug_output_says_nothing_of_the_words() {
        assert!(!format!("{:?}", definition()).contains("secret"));
    }
}
