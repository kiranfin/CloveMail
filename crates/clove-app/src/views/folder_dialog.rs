//! Making, renaming and deleting a folder. The server is asked at once, and the dialog stays
//! until it has answered.

use std::sync::Arc;

use clove_core::mail::{
    AccountId, FolderNameError, KnownFolder, new_folder_path, renamed_folder_path,
};
use clove_store::Folder;
use clove_sync::{ConnectError, FolderEdit, SyncError, SyncState};
use gpui_kit::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, SharedString, Styled as _, Subscription, Window,
    base::TestSupportExt as _, div, px,
};

use super::{inbox::folder_title, sync_status::sync_status};
use crate::{
    components::{
        ActionButton, ButtonKind, Dialog, FieldEvent, FieldState, TextField, field_state, said,
    },
    services::Servers,
    strings, theme,
};

/// What the dialog is for.
pub(crate) enum Task {
    /// A new folder, below `parent` or at the top.
    New {
        parent: Option<Folder>,
    },
    Rename {
        folder: Folder,
    },
    /// Delete one with this many mails.
    Delete {
        folder: Folder,
        mails: usize,
    },
    /// Delete every mail of the trash for good.
    Empty {
        folder: Folder,
        mails: usize,
        /// Whose trash it is.
        address: String,
    },
}

/// The dialog is done with.
pub(crate) struct Closed;

impl EventEmitter<Closed> for FolderDialog {}

pub(crate) struct FolderDialog {
    servers: Arc<dyn Servers>,
    account: AccountId,
    /// All folders of the address, so that no name is taken twice.
    there: Vec<Folder>,
    task: Task,
    field: Option<Entity<FieldState>>,
    trouble: Option<SharedString>,
    /// The name in the field, so that only a new one takes the trouble away. Enter reports a
    /// change too.
    typed_name: String,
    /// The server is asked.
    busy: bool,
    focus: FocusHandle,
    _typed: Option<Subscription>,
}

fn known(folder: &Folder) -> KnownFolder<'_> {
    KnownFolder {
        name: &folder.name,
        delimiter: folder.delimiter.as_deref(),
    }
}

const fn name_trouble(error: FolderNameError) -> strings::Text {
    match error {
        FolderNameError::Empty => strings::NAME_EMPTY,
        FolderNameError::TooLong => strings::NAME_LONG,
        FolderNameError::Forbidden => strings::NAME_FORBIDDEN,
        FolderNameError::Taken => strings::NAME_TAKEN,
    }
}

impl FolderDialog {
    pub(crate) fn new(
        servers: Arc<dyn Servers>,
        account: AccountId,
        there: Vec<Folder>,
        task: Task,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let field = matches!(task, Task::New { .. } | Task::Rename { .. })
            .then(|| field_state(strings::FOLDER_NAME, false, window, cx));
        if let (Some(field), Task::Rename { folder }) = (&field, &task) {
            let name = folder_title(folder);
            field.update(cx, |field, cx| field.set_value(name, window, cx));
        }
        let typed = field.as_ref().map(|field| {
            cx.subscribe(field, |this: &mut Self, _, event, cx| match event {
                FieldEvent::PressEnter { .. } => this.submit(cx),
                FieldEvent::Change => this.typed_over(cx),
                _ => {}
            })
        });
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        Self {
            servers,
            account,
            there,
            task,
            field,
            trouble: None,
            typed_name: String::new(),
            busy: false,
            focus,
            _typed: typed,
        }
    }

    fn name(&self, cx: &Context<Self>) -> String {
        let value = self.field.as_ref().map(|field| field.read(cx).value());
        value.map_or_default(|value| value.to_string())
    }

    fn typed_over(&mut self, cx: &mut Context<Self>) {
        let name = self.name(cx);
        if name != self.typed_name {
            self.typed_name = name;
            self.trouble = None;
            cx.notify();
        }
    }

    /// What the server is asked for, or why the name cannot be used.
    fn edit(&self, cx: &Context<Self>) -> Result<FolderEdit, FolderNameError> {
        let typed = self.name(cx);
        let there: Vec<KnownFolder> = self.there.iter().map(known).collect();
        Ok(match &self.task {
            Task::New { parent } => {
                let parent = parent.as_ref().map(known);
                FolderEdit::Create(new_folder_path(&typed, parent, &there)?)
            }
            Task::Rename { folder } => {
                let name = renamed_folder_path(&typed, known(folder), &there)?;
                FolderEdit::Rename(folder.id, name)
            }
            Task::Delete { folder, .. } => FolderEdit::Delete(folder.id),
            Task::Empty { folder, .. } => FolderEdit::Empty(folder.id),
        })
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let edit = match self.edit(cx) {
            Ok(edit) => edit,
            Err(error) => {
                self.trouble = Some(name_trouble(error).into());
                cx.notify();
                return;
            }
        };
        let answer = self.servers.edit_folder(self.account, edit);
        (self.busy, self.trouble) = (true, None);
        cx.notify();
        cx.spawn(async move |dialog, cx| {
            // No answer comes where the sync is gone.
            let outcome = answer
                .await
                .unwrap_or(Err(SyncError::Connect(ConnectError::Lost)));
            // The window is closing if the dialog is gone, or the user closed it.
            let _ = dialog.update(cx, |this, cx| match outcome {
                Ok(()) => cx.emit(Closed),
                Err(error) => {
                    this.busy = false;
                    this.trouble = Some(match error {
                        SyncError::Connect(ConnectError::Refused) => strings::FOLDER_REFUSED.into(),
                        _ => sync_status(Some(SyncState::Failed(error))).into(),
                    });
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn words(&self) -> (String, strings::Text, ButtonKind) {
        match &self.task {
            Task::New { .. } => (
                strings::NEW_FOLDER.get().to_owned(),
                strings::CREATE,
                ButtonKind::Primary,
            ),
            Task::Rename { .. } => (
                strings::RENAME_TITLE.get().to_owned(),
                strings::RENAME,
                ButtonKind::Primary,
            ),
            Task::Delete { folder, .. } => (
                format!("{}: {}", strings::DELETE_FOLDER, folder_title(folder)),
                strings::REMOVE_FOLDER,
                ButtonKind::Danger,
            ),
            Task::Empty { .. } => (
                strings::EMPTY_TRASH.get().to_owned(),
                strings::DELETE_FOR_GOOD,
                ButtonKind::Danger,
            ),
        }
    }

    /// Names whose mails go, how many, and that they are gone then.
    fn emptying(mails: usize, address: &str) -> String {
        let (of, gone) = if mails == 1 {
            (strings::MAIL_OF, strings::DELETED_ONE)
        } else {
            (strings::MAILS_OF, strings::DELETED_MANY)
        };
        format!("{mails} {of} {address} {gone} {}", strings::NOT_UNDONE)
    }

    fn question(mails: usize) -> String {
        match mails {
            0 => strings::DELETE_EMPTY.get().to_owned(),
            1 => strings::DELETE_ONE_MAIL.get().to_owned(),
            count => format!("{count} {}", strings::DELETE_MAILS),
        }
    }
}

impl Render for FolderDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (title, yes, kind) = self.words();
        let close = cx.entity().downgrade();
        let cancel = move |_: &mut Window, cx: &mut App| {
            // The window is closing if the dialog is gone.
            let _ = close.update(cx, |_, cx| cx.emit(Closed));
        };
        let yes = if self.busy {
            strings::FOLDER_WORKING
        } else {
            yes
        };
        let yes = ActionButton::new("folder-yes", yes, kind)
            .on_click(cx.listener(|this: &mut Self, _, _, cx| this.submit(cx)));
        let no = ActionButton::new("folder-no", strings::CANCEL_FOLDER, ButtonKind::Secondary)
            .on_click(cx.listener(|_, _, _, cx| cx.emit(Closed)));
        let mut dialog = Dialog::new(title, &self.focus, cancel);
        if let Some(field) = &self.field {
            dialog = dialog.child(TextField::new("folder-name", strings::FOLDER_NAME, field));
        }
        match &self.task {
            Task::Delete { mails, .. } => dialog = dialog.child(said(Self::question(*mails))),
            Task::Empty { mails, address, .. } => {
                dialog = dialog.child(said(Self::emptying(*mails, address)));
            }
            Task::New { .. } | Task::Rename { .. } => {}
        }
        if let Some(trouble) = self.trouble.clone() {
            let bad = theme::current(cx).colors.bad;
            let line = said(trouble)
                .id("folder-trouble")
                .test_support()
                .text_size(px(12.))
                .text_color(bad);
            dialog = dialog.child(line);
        }
        div().absolute().inset_0().child(dialog.buttons([yes, no]))
    }
}

impl Focusable for FolderDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
