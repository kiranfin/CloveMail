//! Which of the mails that are there a rule being written would act on. Worked out away from
//! the window thread, and applied from the same list.

use std::path::Path;

use clove_core::{
    mail::{AccountId, Action, FolderId, FolderRole, Mailbox, MessageKey},
    mail_html,
    rules::{Condition, Facts, Rule, RuleDefinition, RuleId, try_rule},
};
use clove_store::MailStore;
use jiff::Timestamp;

/// How many mails are listed.
pub(super) const LISTED: usize = 3;

/// One mail of the list below the preview.
pub(super) struct Sample {
    pub(super) from: Mailbox,
    pub(super) subject: String,
    pub(super) received: i64,
}

/// What a rule would do.
pub(super) struct Preview {
    /// Each mail it fits with what is left for the rule to do.
    pub(super) fits: Vec<(MessageKey, Vec<Action>)>,
    pub(super) samples: Vec<Sample>,
    /// How many a rule above moves or stops already.
    pub(super) taken: usize,
    /// How many could not be checked, their content is not here.
    pub(super) unchecked: usize,
}

impl Preview {
    /// After how many days applying would have the mails deleted for good, if it would.
    pub(super) fn deletes_after(&self) -> Option<u16> {
        let mut actions = self.fits.iter().flat_map(|(_, actions)| actions);
        actions.find_map(|action| match *action {
            Action::TrashFor(days) => Some(days),
            _ => None,
        })
    }

    /// How many mails applying would change.
    pub(super) fn changes(&self) -> usize {
        self.fits.iter().filter(|(_, a)| !a.is_empty()).count()
    }
}

/// Tries `definition` on the inbox of `account`. It runs behind the rules above the one that
/// is edited, `editing`, or behind all of them if it is new.
pub(super) fn preview(
    database: &Path,
    account: AccountId,
    editing: Option<RuleId>,
    definition: RuleDefinition,
) -> clove_store::Result<Preview> {
    let mut store = MailStore::open(database)?;
    let folders = store.folders(account)?;
    let Some(inbox) = folders.iter().find(|f| f.role == Some(FolderRole::Inbox)) else {
        return Ok(Preview {
            fits: Vec::new(),
            samples: Vec::new(),
            taken: 0,
            unchecked: 0,
        });
    };
    let takes: Vec<FolderId> = folders
        .iter()
        .filter(|folder| folder.selectable)
        .map(|folder| folder.id)
        .collect();
    let mut above = store.rules(account)?;
    if let Some(at) = above.iter().position(|rule| Some(rule.id) == editing) {
        above.truncate(at);
    }
    let rule = Rule {
        id: editing.unwrap_or(RuleId(0)),
        account,
        enabled: true,
        definition,
    };
    try_all(&mut store, inbox.id, &above, &rule, &takes)
}

fn try_all(
    store: &mut MailStore,
    inbox: FolderId,
    above: &[Rule],
    rule: &Rule,
    folders: &[FolderId],
) -> clove_store::Result<Preview> {
    let mine = store.own_addresses()?;
    let all = above.iter().chain([rule]);
    let needs = all
        .flat_map(|rule| &rule.definition.conditions)
        .any(Condition::needs_content);
    let mut found = Preview {
        fits: Vec::new(),
        samples: Vec::new(),
        taken: 0,
        unchecked: 0,
    };
    for mail in store.whole_folder(inbox)? {
        let body = if needs { store.body(mail.key)? } else { None };
        if needs && body.is_none() {
            found.unchecked += 1;
            continue;
        }
        let body = body.unwrap_or_default();
        let text = mail_html::readable(body.text.as_deref(), body.html.as_deref());
        let facts = Facts {
            envelope: &mail.envelope,
            text: &text,
            has_attachments: mail.has_attachments,
            mine: &mine,
            known_sender: store.written_to(mail.envelope.from.address())?,
        };
        let Some(tried) = try_rule(above, rule, &facts, folders) else {
            continue;
        };
        found.taken += usize::from(tried.taken);
        found.fits.push((mail.key, tried.actions));
        if found.samples.len() < LISTED {
            found.samples.push(Sample {
                from: mail.envelope.from,
                subject: mail.envelope.subject,
                received: mail.envelope.received,
            });
        }
    }
    Ok(found)
}

/// Writes the rule and, with `apply`, does it with the mails of its preview.
pub(super) fn write(
    database: &Path,
    account: AccountId,
    editing: Option<RuleId>,
    definition: &RuleDefinition,
    apply: bool,
) -> clove_store::Result<()> {
    let found = apply.then(|| preview(database, account, editing, definition.clone()));
    let found = found.transpose()?;
    let mut store = MailStore::open(database)?;
    let id = match editing {
        Some(id) => {
            store.change_rule(id, definition)?;
            id
        }
        None => store.add_rule(account, definition)?,
    };
    let now = Timestamp::now().as_second();
    for (key, actions) in found.into_iter().flat_map(|found| found.fits) {
        store.apply_rule(key, id, &actions, now)?;
    }
    Ok(())
}
