//! The dialog that writes a rule. It shows what the rule would do with the mails that are
//! there, and saves it, applies it or deletes it.

use std::{path::PathBuf, sync::Arc};

use clove_core::{
    mail::AccountId,
    rules::{Compare, Matching, Rule, RuleDefinition, RuleId},
};
use clove_store::{Folder, MailStore};
use gpui_kit::{App, AppContext as _, Context, EventEmitter, FocusHandle, Focusable, Window};

use super::{
    editor_rows::{ConditionRow, DeedRow},
    form::{ConditionLine, DeedLine, Do, Kind, build, lines},
    preview::{Preview, preview, write},
    sentence::folder_name,
};
use crate::{components::Choice, services::Servers, strings};

/// What the dialog starts with.
pub(crate) enum Start {
    /// An empty rule.
    New,
    /// A rule with these conditions, from a mail.
    FromMail(RuleDefinition),
    /// A saved one.
    Edit(Rule),
}

/// The dialog is done with.
pub(crate) struct EditorDone {
    /// Something was written.
    pub(crate) changed: bool,
}

impl EventEmitter<EditorDone> for RuleEditor {}

/// Where the preview stands.
pub(super) enum Looked {
    Incomplete,
    Running,
    Failed,
    Ready(Preview),
}

pub(crate) struct RuleEditor {
    database: PathBuf,
    servers: Arc<dyn Servers>,
    account: AccountId,
    pub(super) folders: Vec<Folder>,
    pub(super) editing: Option<RuleId>,
    pub(super) from_mail: bool,
    pub(super) matching_choice: Choice<Matching>,
    pub(super) matching: Matching,
    pub(super) conditions: Vec<ConditionRow>,
    pub(super) deeds: Vec<DeedRow>,
    pub(super) looked: Looked,
    /// Why it cannot be saved, once that was tried.
    pub(super) trouble: Option<strings::Text>,
    /// Delete was clicked once.
    pub(super) sure: bool,
    /// Something is being written.
    pub(super) busy: bool,
    /// Counts the previews, so that a late one is dropped.
    turn: u64,
    /// Numbers the lines, so that each keeps its own names.
    pub(super) next: u64,
    pub(super) focus: FocusHandle,
}

/// The lines the dialog starts with.
fn first_lines(
    definition: Option<&RuleDefinition>,
    from_mail: bool,
) -> (Vec<ConditionLine>, Vec<DeedLine>) {
    let unmoved = DeedLine::new(Do::Move);
    let Some(definition) = definition else {
        let condition = ConditionLine {
            kind: Kind::Sender,
            compare: Compare::Contains,
            value: String::new(),
        };
        return (vec![condition], vec![unmoved]);
    };
    let (conditions, mut deeds) = lines(definition);
    // A mail gives the conditions; what to do with it is still to be said.
    if from_mail && deeds.is_empty() {
        deeds.push(unmoved);
    }
    (conditions, deeds)
}

fn matching_choice(
    chosen: Matching,
    window: &mut Window,
    cx: &mut Context<RuleEditor>,
) -> Choice<Matching> {
    let options = [
        (Matching::All, strings::MATCH_ALL.get()),
        (Matching::Any, strings::MATCH_ANY.get()),
    ];
    let pick = |this: &mut RuleEditor, picked, _: &mut Window, cx: &mut Context<RuleEditor>| {
        this.matching = picked;
        this.changed(cx);
    };
    Choice::new(&options, &chosen, pick, window, cx).full_width()
}

impl RuleEditor {
    pub(crate) fn new(
        database: PathBuf,
        servers: Arc<dyn Servers>,
        account: AccountId,
        start: Start,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let folders = MailStore::open(&database).and_then(|store| store.folders(account));
        let folders = folders
            .inspect_err(|error| tracing::warn!(%error, "no folders for a rule"))
            .unwrap_or_default();
        let (editing, from_mail, definition) = match start {
            Start::New => (None, false, None),
            Start::FromMail(definition) => (None, true, Some(definition)),
            Start::Edit(rule) => (Some(rule.id), false, Some(rule.definition)),
        };
        let matching = definition.as_ref().map_or(Matching::All, |d| d.matching);
        let (conditions, deeds) = first_lines(definition.as_ref(), from_mail);
        let matching_choice = matching_choice(matching, window, cx);
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let mut editor = Self {
            database,
            servers,
            account,
            folders,
            editing,
            from_mail,
            matching_choice,
            matching,
            conditions: Vec::new(),
            deeds: Vec::new(),
            looked: Looked::Incomplete,
            trouble: None,
            sure: false,
            busy: false,
            turn: 0,
            next: 0,
            focus,
        };
        for line in conditions {
            editor.add_condition(line, window, cx);
        }
        for line in deeds {
            editor.add_deed(line, window, cx);
        }
        editor.changed(cx);
        editor
    }

    /// The rule as the lines say it now, or what is missing.
    fn definition(&self, cx: &Context<Self>) -> Result<RuleDefinition, strings::Text> {
        let conditions: Vec<_> = self
            .conditions
            .iter()
            .map(|row| ConditionLine {
                kind: row.kind,
                compare: row.compare,
                value: row.value.read(cx).value().to_string(),
            })
            .collect();
        let deeds: Vec<_> = self
            .deeds
            .iter()
            .map(|row| DeedLine {
                what: row.what,
                folder: row.folder,
                days: row.days.read(cx).value().to_string(),
            })
            .collect();
        let none = RuleDefinition::default();
        build(self.matching, &conditions, &deeds, |to| {
            Some(folder_name(&none, to, &self.folders))
        })
    }

    /// Looks again at what the rule would do.
    pub(super) fn changed(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        self.sure = false;
        cx.notify();
        let Ok(definition) = self.definition(cx) else {
            self.looked = Looked::Incomplete;
            return;
        };
        self.trouble = None;
        self.looked = Looked::Running;
        let (turn, database) = (self.turn, self.database.clone());
        let (account, editing) = (self.account, self.editing);
        cx.spawn(async move |editor, cx| {
            let found = cx
                .background_spawn(async move { preview(&database, account, editing, definition) })
                .await;
            // The window is closing if the editor is gone.
            let _ = editor.update(cx, |this, cx| {
                if this.turn != turn {
                    return;
                }
                this.looked = match found {
                    Ok(found) => Looked::Ready(found),
                    Err(error) => {
                        tracing::warn!(%error, "a rule cannot be tried");
                        Looked::Failed
                    }
                };
                cx.notify();
            });
        })
        .detach();
    }

    /// Writes the rule and, with `apply`, does it with the mails of the preview.
    pub(super) fn save(&mut self, apply: bool, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let definition = match self.definition(cx) {
            Ok(definition) => definition,
            Err(missing) => {
                self.trouble = Some(missing);
                cx.notify();
                return;
            }
        };
        let (database, account) = (self.database.clone(), self.account);
        let editing = self.editing;
        self.busy = true;
        cx.notify();
        cx.spawn(async move |editor, cx| {
            let written = cx
                .background_spawn(
                    async move { write(&database, account, editing, &definition, apply) },
                )
                .await;
            // The window is closing if the editor is gone.
            let _ = editor.update(cx, |this, cx| match written {
                Ok(()) => {
                    if apply {
                        this.servers.push(this.account);
                    }
                    cx.emit(EditorDone { changed: true });
                }
                Err(error) => {
                    tracing::warn!(%error, "a rule was not saved");
                    this.busy = false;
                    this.trouble = Some(strings::RULE_NOT_SAVED);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Deletes the rule at the second click.
    pub(super) fn delete(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.editing else {
            return;
        };
        if !self.sure {
            self.sure = true;
            cx.notify();
            return;
        }
        let removed = MailStore::open(&self.database).and_then(|mut store| store.remove_rule(id));
        match removed {
            Ok(()) => cx.emit(EditorDone { changed: true }),
            Err(error) => {
                tracing::warn!(%error, "a rule was not deleted");
                self.trouble = Some(strings::RULE_NOT_SAVED);
                cx.notify();
            }
        }
    }
}

impl Focusable for RuleEditor {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
