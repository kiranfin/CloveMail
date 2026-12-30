//! The lines of the dialog of a rule, and the rule they make.

use clove_core::{
    mail::FolderId,
    rules::{Addressed, Compare, Condition, Deed, Matching, Part, RuleDefinition},
};

use crate::strings;

/// Bytes of a megabyte, as sizes are shown.
const MEGABYTE: u64 = 1024 * 1024;

/// What a line of a condition looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Sender,
    Recipient,
    Subject,
    Text,
    List,
    Attachment,
    Larger,
    OnlyMe,
    AmongMany,
    Known,
}

impl Kind {
    pub(super) const ALL: [(Self, strings::Text); 10] = [
        (Self::Sender, strings::PART_SENDER),
        (Self::Recipient, strings::PART_RECIPIENT),
        (Self::Subject, strings::PART_SUBJECT),
        (Self::Text, strings::PART_TEXT),
        (Self::List, strings::KIND_LIST),
        (Self::Attachment, strings::KIND_ATTACHMENT),
        (Self::Larger, strings::KIND_LARGER),
        (Self::OnlyMe, strings::KIND_ONLY_ME),
        (Self::AmongMany, strings::KIND_MANY),
        (Self::Known, strings::KIND_KNOWN),
    ];

    const fn part(self) -> Option<Part> {
        match self {
            Self::Sender => Some(Part::Sender),
            Self::Recipient => Some(Part::Recipient),
            Self::Subject => Some(Part::Subject),
            Self::Text => Some(Part::Text),
            _ => None,
        }
    }

    /// Whether words are compared in one of several ways.
    pub(super) const fn compares(self) -> bool {
        self.part().is_some()
    }

    /// Whether something is typed for it.
    pub(super) const fn typed(self) -> bool {
        self.compares() || matches!(self, Self::List | Self::Larger)
    }
}

/// One condition as it stands in the dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ConditionLine {
    pub(super) kind: Kind,
    pub(super) compare: Compare,
    pub(super) value: String,
}

/// What a line of the deeds does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Do {
    Move,
    Read,
    Star,
    Trash,
    Important,
    NotImportant,
    Stop,
}

impl Do {
    pub(super) const ALL: [(Self, strings::Text); 7] = [
        (Self::Move, strings::PICK_MOVE),
        (Self::Read, strings::PICK_READ),
        (Self::Star, strings::PICK_STAR),
        (Self::Trash, strings::PICK_TRASH),
        (Self::Important, strings::PICK_IMPORTANT),
        (Self::NotImportant, strings::PICK_NOT_IMPORTANT),
        (Self::Stop, strings::PICK_STOP),
    ];
}

/// One deed as it stands in the dialog; the folder only counts for a move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct DeedLine {
    pub(super) what: Do,
    pub(super) folder: Option<FolderId>,
}

fn megabytes(typed: &str) -> Option<u64> {
    let number: f64 = typed.trim().replace(',', ".").parse().ok()?;
    let bytes = number * 1_048_576.0;
    // Finite, not negative and far below what a mail can be.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let bytes = (0.0..1e15).contains(&bytes).then(|| bytes.round() as u64);
    bytes
}

fn condition(line: &ConditionLine) -> Result<Condition, strings::Text> {
    let value = line.value.trim();
    if line.kind.typed() && value.is_empty() {
        return Err(strings::NEEDS_VALUE);
    }
    if let Some(part) = line.kind.part() {
        return Ok(Condition::Words {
            part,
            compare: line.compare,
            value: value.to_owned(),
        });
    }
    Ok(match line.kind {
        Kind::List => Condition::List(value.to_owned()),
        Kind::Larger => Condition::LargerThan(megabytes(value).ok_or(strings::NEEDS_SIZE)?),
        Kind::Attachment => Condition::HasAttachment,
        Kind::OnlyMe => Condition::Addressed(Addressed::OnlyMe),
        Kind::AmongMany => Condition::Addressed(Addressed::AmongMany),
        _ => Condition::KnownSender,
    })
}

fn deed(line: DeedLine) -> Result<Deed, strings::Text> {
    Ok(match line.what {
        Do::Move => Deed::MoveTo(line.folder.ok_or(strings::NEEDS_FOLDER)?),
        Do::Read => Deed::MarkRead,
        Do::Star => Deed::Star,
        Do::Trash => Deed::Trash,
        Do::Important => Deed::Important,
        Do::NotImportant => Deed::NotImportant,
        Do::Stop => Deed::Stop,
    })
}

/// The rule of the lines, or what is missing. `name` says what a folder is called.
pub(super) fn build(
    matching: Matching,
    conditions: &[ConditionLine],
    deeds: &[DeedLine],
    name: impl Fn(FolderId) -> Option<String>,
) -> Result<RuleDefinition, strings::Text> {
    if conditions.is_empty() {
        return Err(strings::NEEDS_CONDITION);
    }
    if deeds.is_empty() {
        return Err(strings::NEEDS_DEED);
    }
    let deeds: Vec<Deed> = deeds
        .iter()
        .map(|&line| deed(line))
        .collect::<Result<_, _>>()?;
    let folder = deeds.iter().find_map(|deed| match deed {
        Deed::MoveTo(to) => name(*to),
        _ => None,
    });
    Ok(RuleDefinition {
        matching,
        conditions: conditions.iter().map(condition).collect::<Result<_, _>>()?,
        deeds,
        folder,
    })
}

fn condition_line(condition: &Condition) -> ConditionLine {
    let line = |kind, compare, value: String| ConditionLine {
        kind,
        compare,
        value,
    };
    let plain = |kind| line(kind, Compare::Contains, String::new());
    match condition {
        Condition::Words {
            part,
            compare,
            value,
        } => {
            let kind = match part {
                Part::Sender => Kind::Sender,
                Part::Recipient => Kind::Recipient,
                Part::Subject => Kind::Subject,
                Part::Text => Kind::Text,
            };
            line(kind, *compare, value.clone())
        }
        Condition::List(list) => line(Kind::List, Compare::Is, list.clone()),
        Condition::LargerThan(bytes) => {
            let tenths = (bytes * 10 + MEGABYTE / 2) / MEGABYTE;
            let size = match tenths % 10 {
                0 => (tenths / 10).to_string(),
                rest => format!("{}{}{rest}", tenths / 10, strings::DECIMAL_SIGN),
            };
            line(Kind::Larger, Compare::Contains, size)
        }
        Condition::HasAttachment => plain(Kind::Attachment),
        Condition::Addressed(Addressed::OnlyMe) => plain(Kind::OnlyMe),
        Condition::Addressed(Addressed::AmongMany) => plain(Kind::AmongMany),
        Condition::KnownSender => plain(Kind::Known),
    }
}

/// The lines a saved rule is edited with.
pub(super) fn lines(rule: &RuleDefinition) -> (Vec<ConditionLine>, Vec<DeedLine>) {
    let conditions = rule.conditions.iter().map(condition_line).collect();
    let deeds = rule.deeds.iter().map(|&deed| {
        let (what, folder) = match deed {
            Deed::MoveTo(to) => (Do::Move, Some(to)),
            Deed::MarkRead => (Do::Read, None),
            Deed::Star => (Do::Star, None),
            Deed::Trash => (Do::Trash, None),
            Deed::Important => (Do::Important, None),
            Deed::NotImportant => (Do::NotImportant, None),
            Deed::Stop => (Do::Stop, None),
        };
        DeedLine { what, folder }
    });
    (conditions, deeds.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(kind: Kind, value: &str) -> ConditionLine {
        ConditionLine {
            kind,
            compare: Compare::EndsWith,
            value: value.to_owned(),
        }
    }

    const READ: DeedLine = DeedLine {
        what: Do::Read,
        folder: None,
    };

    fn made(line: ConditionLine) -> Result<RuleDefinition, strings::Text> {
        build(Matching::All, &[line], &[READ], |_| None)
    }

    #[test]
    fn what_is_missing_is_named() {
        let none = |conditions: &[ConditionLine], deeds: &[DeedLine]| {
            build(Matching::All, conditions, deeds, |_| None).unwrap_err()
        };
        let line = typed(Kind::Sender, "a");
        let nowhere = DeedLine {
            what: Do::Move,
            folder: None,
        };

        assert_eq!(none(&[], &[READ]), strings::NEEDS_CONDITION);
        assert_eq!(none(std::slice::from_ref(&line), &[]), strings::NEEDS_DEED);
        assert_eq!(none(&[line], &[nowhere]), strings::NEEDS_FOLDER);
        assert_eq!(made(typed(Kind::Subject, "  ")), Err(strings::NEEDS_VALUE));
        for size in ["viel", "-1", "inf", "NaN"] {
            assert_eq!(
                made(typed(Kind::Larger, size)),
                Err(strings::NEEDS_SIZE),
                "{size}"
            );
        }
    }

    #[test]
    fn a_saved_rule_comes_back_from_its_own_lines() {
        let moved = DeedLine {
            what: Do::Move,
            folder: Some(FolderId(4)),
        };
        let conditions = [
            typed(Kind::Sender, "@shop.example"),
            typed(Kind::Larger, "1,5"),
            typed(Kind::Known, ""),
        ];
        let name = |_| Some("Laden".to_owned());
        let rule = build(Matching::Any, &conditions, &[moved, READ], name).unwrap();

        let (conditions, deeds) = lines(&rule);
        let again = build(Matching::Any, &conditions, &deeds, name).unwrap();

        assert_eq!(again, rule);
        assert_eq!(rule.folder.as_deref(), Some("Laden"));
        assert_eq!(rule.conditions[1], Condition::LargerThan(1_572_864));
    }
}
