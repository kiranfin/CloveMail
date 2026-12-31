//! A rule read as a sentence.

use clove_core::{
    mail::{FolderId, file_size},
    rules::{Addressed, Compare, Condition, Deed, Matching, Part, RuleDefinition},
};
use clove_store::Folder;

use crate::{components::Run, strings, views::inbox::folder_title};

fn plain(text: impl Into<String>) -> Run {
    Run {
        text: text.into(),
        strong: false,
    }
}

fn strong(text: impl Into<String>) -> Run {
    Run {
        text: text.into(),
        strong: true,
    }
}

pub(super) const fn part_name(part: Part) -> strings::Text {
    match part {
        Part::Sender => strings::PART_SENDER,
        Part::Recipient => strings::PART_RECIPIENT,
        Part::Subject => strings::PART_SUBJECT,
        Part::Text => strings::PART_TEXT,
    }
}

pub(super) const fn compare_name(compare: Compare) -> strings::Text {
    match compare {
        Compare::Contains => strings::CONTAINS,
        Compare::Is => strings::IS,
        Compare::EndsWith => strings::ENDS_WITH,
    }
}

fn condition(one: &Condition) -> Vec<Run> {
    let named = |name: strings::Text| vec![strong(name.get())];
    match one {
        Condition::Words {
            part,
            compare,
            value,
        } => vec![
            strong(part_name(*part).get()),
            plain(format!(" {} ", compare_name(*compare))),
            strong(value.clone()),
        ],
        Condition::List(list) => vec![
            strong(strings::KIND_LIST.get()),
            plain(format!(" {} ", strings::IS)),
            strong(list.clone()),
        ],
        Condition::HasAttachment => named(strings::KIND_ATTACHMENT),
        Condition::LargerThan(bytes) => vec![
            plain(strings::LARGER_THAN.get()),
            strong(file_size(
                *bytes,
                strings::DECIMAL_SIGN.get().chars().next().unwrap_or('.'),
            )),
        ],
        Condition::Addressed(Addressed::OnlyMe) => named(strings::KIND_ONLY_ME),
        Condition::Addressed(Addressed::AmongMany) => named(strings::KIND_MANY),
        Condition::KnownSender => named(strings::KIND_KNOWN),
    }
}

/// The name of the folder a rule moves to: its name now, or the one it had.
pub(super) fn folder_name(rule: &RuleDefinition, to: FolderId, folders: &[Folder]) -> String {
    match folders.iter().find(|folder| folder.id == to) {
        Some(folder) => folder_title(folder).to_string(),
        None => rule
            .folder
            .clone()
            .unwrap_or_else(|| strings::SOME_FOLDER.get().to_owned()),
    }
}

/// "1 Tag" or "30 Tagen", as it stands behind "nach".
pub(super) fn day_count(days: u16) -> String {
    let unit = if days == 1 {
        strings::ONE_DAY
    } else {
        strings::MANY_DAYS
    };
    format!("{days}{unit}")
}

fn deed(rule: &RuleDefinition, one: Deed, folders: &[Folder]) -> Vec<Run> {
    let done = |text: strings::Text| vec![strong(text.get())];
    match one {
        Deed::MoveTo(to) => vec![strong(format!(
            "{}{}",
            strings::DO_MOVE,
            folder_name(rule, to, folders)
        ))],
        Deed::MarkRead => done(strings::DO_READ),
        Deed::Star => done(strings::DO_STAR),
        Deed::Trash => done(strings::DO_TRASH),
        Deed::TrashFor(days) => vec![strong(format!(
            "{}{}",
            strings::DO_TRASH_AFTER,
            day_count(days)
        ))],
        Deed::Important => done(strings::DO_IMPORTANT),
        Deed::NotImportant => done(strings::DO_NOT_IMPORTANT),
        Deed::Stop => done(strings::DO_STOP),
    }
}

fn joined(parts: impl Iterator<Item = Vec<Run>>, between: strings::Text) -> Vec<Run> {
    let mut all = Vec::new();
    for part in parts {
        if !all.is_empty() {
            all.push(plain(between.get()));
        }
        all.extend(part);
    }
    all
}

/// "If this, then that."
pub(super) fn sentence(rule: &RuleDefinition, folders: &[Folder]) -> Vec<Run> {
    let between = match rule.matching {
        Matching::All => strings::AND,
        Matching::Any => strings::OR,
    };
    let mut all = vec![plain(strings::WHEN.get())];
    all.extend(joined(rule.conditions.iter().map(condition), between));
    all.push(plain(strings::THEN.get()));
    let deeds = rule.deeds.iter().map(|&one| deed(rule, one, folders));
    all.extend(joined(deeds, strings::AND));
    all.push(plain("."));
    all
}
