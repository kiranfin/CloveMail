//! The search for the folder that picked mails shall go to.

use std::{collections::HashSet, ops::Range};

use clove_core::mail::{
    FolderId, FolderRole, MessageKey, TreeFolder, folder_rows, matching_folders,
};
use clove_store::Folder;
use gpui_kit::{
    AnyElement, App, Context, Entity, EventEmitter, FocusHandle, Focusable,
    InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _, Render, ScrollStrategy,
    SharedString, Styled as _, Subscription, UniformListScrollHandle, Window,
    base::TestSupportExt as _, div, px, uniform_list,
};

use crate::{
    components::{
        Dialog, FieldEvent, FieldState, PICK_ROW, PickRow, Scrolled, TextField, field_state, icon,
        said,
    },
    strings, theme,
    views::inbox::{folder_glyph, folder_label},
};

/// How many folders show at once.
const SHOWN: usize = 8;

/// How the search ended: with a folder, or without one.
pub(crate) struct Picked(pub(crate) Option<FolderId>);

impl EventEmitter<Picked> for MovePicker {}

/// One folder to choose.
struct Choice {
    id: FolderId,
    glyph: &'static str,
    label: SharedString,
    /// The names of the folders above it and its own, which is what is searched.
    path: String,
    /// The address and the folders above it.
    place: SharedString,
}

/// The dialog of the search.
pub(crate) struct MovePicker {
    pub(crate) keys: Vec<MessageKey>,
    field: Entity<FieldState>,
    choices: Vec<Choice>,
    /// Which of them fit what was typed.
    shown: Vec<usize>,
    cursor: usize,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
    _typed: Subscription,
}

/// The folders mails can go to, in the order of the tree. Drafts are no place for them, and
/// `from` is where they are.
fn choices(folders: &[Folder], address: &str, from: Option<FolderId>) -> Vec<Choice> {
    let tree: Vec<TreeFolder> = folders
        .iter()
        .map(|folder| TreeFolder {
            id: folder.id,
            name: folder.name.clone(),
            delimiter: folder.delimiter.clone(),
            role: folder.role,
            selectable: folder.selectable,
            unread: 0,
        })
        .collect();
    let mut open = HashSet::new();
    // Every level that opens brings more levels that can be opened.
    loop {
        let rows = folder_rows(&tree, &open);
        let closed: Vec<String> = rows
            .iter()
            .filter(|row| row.open == Some(false))
            .map(|row| row.path.clone())
            .collect();
        if closed.is_empty() {
            break;
        }
        open.extend(closed);
    }
    let mut above: Vec<SharedString> = Vec::new();
    let mut choices = Vec::new();
    for row in folder_rows(&tree, &open) {
        let label = folder_label(row.role, &row.label);
        above.truncate(usize::from(row.depth));
        let mut levels: Vec<&str> = above.iter().map(AsRef::as_ref).collect();
        let place = [&[address], levels.as_slice()].concat().join(" / ");
        levels.push(&label);
        let path = levels.join(" / ");
        above.push(label.clone());
        let takes = row.role != Some(FolderRole::Drafts);
        if let Some(id) = row.id.filter(|&id| takes && Some(id) != from) {
            choices.push(Choice {
                id,
                glyph: folder_glyph(row.role),
                label,
                path,
                place: place.into(),
            });
        }
    }
    choices
}

impl MovePicker {
    pub(crate) fn new(
        keys: Vec<MessageKey>,
        folders: &[Folder],
        address: &str,
        from: Option<FolderId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let field = field_state(strings::FOLDER_SEARCH, false, window, cx);
        let typed = cx.subscribe(&field, |this, _, event, cx| {
            if matches!(event, FieldEvent::Change) {
                this.filter(cx);
            }
        });
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let choices = choices(folders, address, from);
        Self {
            keys,
            field,
            shown: (0..choices.len()).collect(),
            choices,
            cursor: 0,
            focus,
            scroll: UniformListScrollHandle::new(),
            _typed: typed,
        }
    }

    fn filter(&mut self, cx: &mut Context<Self>) {
        let typed = self.field.read(cx).value();
        let paths: Vec<&str> = self.choices.iter().map(|c| c.path.as_str()).collect();
        self.shown = matching_folders(&typed, &paths);
        self.cursor = 0;
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    fn pick(&mut self, row: usize, cx: &mut Context<Self>) {
        if let Some(&at) = self.shown.get(row) {
            cx.emit(Picked(Some(self.choices[at].id)));
        }
    }

    fn on_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let last = self.shown.len().saturating_sub(1);
        match event.keystroke.key.as_str() {
            "up" => self.cursor = self.cursor.saturating_sub(1),
            "down" => self.cursor = (self.cursor + 1).min(last),
            "enter" => self.pick(self.cursor, cx),
            _ => return,
        }
        self.scroll
            .scroll_to_item(self.cursor, ScrollStrategy::Nearest);
        cx.stop_propagation();
        cx.notify();
    }

    fn rows(
        &mut self,
        range: Range<usize>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let text = theme::current(cx).colors.text;
        let rows = range.filter_map(|row| Some((row, *self.shown.get(row)?)));
        rows.map(|(row, at)| {
            let choice = &self.choices[at];
            let id = ("pick", u64::try_from(choice.id.0).unwrap_or_default());
            let pick = cx.listener(move |this: &mut Self, _, _, cx| this.pick(row, cx));
            PickRow::new(
                id,
                icon(choice.glyph, text),
                choice.label.clone(),
                choice.place.clone(),
                pick,
            )
            .chosen(row == self.cursor)
            .into_any_element()
        })
        .collect()
    }

    fn list(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.shown.is_empty() {
            let muted = theme::current(cx).colors.muted;
            return said(strings::NO_FOLDER_FOUND)
                .id("no-folder-found")
                .test_support()
                .text_color(muted)
                .into_any_element();
        }
        let rows = uniform_list("pick-rows", self.shown.len(), cx.processor(Self::rows));
        let height = f32::from(u8::try_from(self.shown.len().min(SHOWN)).unwrap_or(u8::MAX));
        Scrolled::rows("pick-scroll", rows, &self.scroll)
            .h(px(height * PICK_ROW))
            .into_any_element()
    }
}

impl Render for MovePicker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = match self.keys.len() {
            1 => strings::MOVE_ONE.get().to_owned(),
            count => format!("{count} {}", strings::MOVE_MANY),
        };
        let close = cx.entity().downgrade();
        let cancel = move |_: &mut Window, cx: &mut App| {
            // The window is closing if the picker is gone.
            let _ = close.update(cx, |_, cx| cx.emit(Picked(None)));
        };
        let muted = theme::current(cx).colors.muted;
        let search = div()
            .capture_key_down(cx.listener(|this: &mut Self, event, _, cx| this.on_key(event, cx)))
            .child(TextField::new("folder-search", strings::FOLDER_SEARCH, &self.field).bare());
        let hint = said(strings::MOVE_HINT)
            .text_size(px(12.))
            .text_color(muted);
        let dialog = Dialog::new(title, &self.focus, cancel)
            .child(search)
            .child(self.list(cx))
            .child(hint);
        div().absolute().inset_0().child(dialog)
    }
}

impl Focusable for MovePicker {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
