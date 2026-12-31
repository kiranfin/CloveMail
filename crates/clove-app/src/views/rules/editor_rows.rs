//! The lines of the dialog of a rule on screen, with their choices and fields.

use clove_core::{
    mail::{FolderId, FolderRole},
    rules::Compare,
};
use clove_store::Folder;
use gpui_kit::{Context, Entity, Subscription, Window};

use super::{
    editor::RuleEditor,
    form::{ConditionLine, DeedLine, Do, Kind},
    sentence::compare_name,
};
use crate::{
    components::{Choice, FieldEvent, FieldState, field_state},
    strings,
    views::inbox::folder_title,
};

/// One condition on screen.
pub(super) struct ConditionRow {
    pub(super) id: u64,
    pub(super) kind: Kind,
    pub(super) compare: Compare,
    pub(super) kind_choice: Choice<Kind>,
    pub(super) compare_choice: Choice<Compare>,
    pub(super) value: Entity<FieldState>,
    _typed: Subscription,
}

/// One deed on screen.
pub(super) struct DeedRow {
    pub(super) id: u64,
    pub(super) what: Do,
    pub(super) folder: Option<FolderId>,
    pub(super) what_choice: Choice<Do>,
    pub(super) folder_choice: Choice<Option<FolderId>>,
    pub(super) days: Entity<FieldState>,
    _typed: Subscription,
}

/// The folders a rule can move to.
fn targets(folders: &[Folder]) -> Vec<(Option<FolderId>, String)> {
    folders
        .iter()
        .filter(|folder| folder.selectable)
        .filter(|f| !matches!(f.role, Some(FolderRole::Inbox | FolderRole::Drafts)))
        .map(|folder| (Some(folder.id), folder_title(folder).to_string()))
        .collect()
}

fn kind_choice(
    id: u64,
    chosen: Kind,
    window: &mut Window,
    cx: &mut Context<RuleEditor>,
) -> Choice<Kind> {
    let kinds = Kind::ALL.map(|(kind, name)| (kind, name.get()));
    let pick = move |this: &mut RuleEditor, kind, _: &mut Window, cx: &mut Context<RuleEditor>| {
        if let Some(row) = this.conditions.iter_mut().find(|row| row.id == id) {
            row.kind = kind;
        }
        this.changed(cx);
    };
    Choice::new(&kinds, &chosen, pick, window, cx).full_width()
}

fn compare_choice(
    id: u64,
    chosen: Compare,
    window: &mut Window,
    cx: &mut Context<RuleEditor>,
) -> Choice<Compare> {
    let compares = [Compare::Contains, Compare::Is, Compare::EndsWith];
    let compares = compares.map(|one| (one, compare_name(one).get()));
    let pick =
        move |this: &mut RuleEditor, compare, _: &mut Window, cx: &mut Context<RuleEditor>| {
            if let Some(row) = this.conditions.iter_mut().find(|row| row.id == id) {
                row.compare = compare;
            }
            this.changed(cx);
        };
    Choice::new(&compares, &chosen, pick, window, cx).full_width()
}

/// A field of a line that has the rule tried again as it is typed in.
fn line_field(
    name: strings::Text,
    value: String,
    window: &mut Window,
    cx: &mut Context<RuleEditor>,
) -> (Entity<FieldState>, Subscription) {
    let field = field_state(name, false, window, cx);
    field.update(cx, |field, cx| field.set_value(value, window, cx));
    let typed = cx.subscribe(&field, |this: &mut RuleEditor, _, event, cx| {
        if matches!(event, FieldEvent::Change) {
            this.changed(cx);
        }
    });
    (field, typed)
}

impl RuleEditor {
    pub(super) fn add_condition(
        &mut self,
        line: ConditionLine,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.next += 1;
        let id = self.next;
        let kind_choice = kind_choice(id, line.kind, window, cx);
        let compare_choice = compare_choice(id, line.compare, window, cx);
        let (value, typed) = line_field(strings::VALUE, line.value, window, cx);
        self.conditions.push(ConditionRow {
            id,
            kind: line.kind,
            compare: line.compare,
            kind_choice,
            compare_choice,
            value,
            _typed: typed,
        });
    }

    pub(super) fn add_deed(&mut self, line: DeedLine, window: &mut Window, cx: &mut Context<Self>) {
        self.next += 1;
        let id = self.next;
        let deeds = Do::ALL.map(|(what, name)| (what, name.get()));
        let what_choice = Choice::new(
            &deeds,
            &line.what,
            move |this: &mut Self, what, _, cx| {
                if let Some(row) = this.deeds.iter_mut().find(|row| row.id == id) {
                    row.what = what;
                }
                this.changed(cx);
            },
            window,
            cx,
        )
        .full_width();
        // A folder that went stays unchosen.
        let targets = targets(&self.folders);
        let folder = line
            .folder
            .filter(|to| targets.iter().any(|t| t.0 == Some(*to)));
        let folder_choice = Choice::new(
            &targets,
            &folder,
            move |this: &mut Self, folder, _, cx| {
                if let Some(row) = this.deeds.iter_mut().find(|row| row.id == id) {
                    row.folder = folder;
                }
                this.changed(cx);
            },
            window,
            cx,
        )
        .full_width();
        let (days, typed) = line_field(strings::KEEP_DAYS_NAME, line.days, window, cx);
        self.deeds.push(DeedRow {
            id,
            what: line.what,
            folder,
            what_choice,
            folder_choice,
            days,
            _typed: typed,
        });
    }
}
