//! A mail while it is written: its fields, and saving them as they change.

mod page;
mod save;

use std::{path::PathBuf, rc::Rc};

use clove_core::{
    compose::{
        Draft, DraftId, Format, format, recipient_text, to_html, typed_recipients, without_quote,
    },
    mail::{Account, AccountId},
    mail_html::{self, Document},
};
use gpui_kit::{Context, Entity, EventEmitter, Focusable as _, Subscription, Window};

use crate::{
    components::{AreaState, FieldEvent, FieldState, area_state, field_state},
    strings,
};

pub(crate) use save::Closed;

/// What the window has to do for a composer.
pub(crate) enum ComposerEvent {
    /// The draft or its title changed.
    Changed,
    /// The server copy is due.
    Upload(DraftId),
}

impl EventEmitter<ComposerEvent> for Composer {}

/// The fields of one mail.
pub(crate) struct Composer {
    database: PathBuf,
    accounts: Vec<Account>,
    id: Option<DraftId>,
    /// The draft as it was last saved, to tell what changed.
    written: Draft,
    account: AccountId,
    from: String,
    to: Entity<FieldState>,
    cc: Entity<FieldState>,
    bcc: Entity<FieldState>,
    subject: Entity<FieldState>,
    text: Entity<AreaState>,
    copies_shown: bool,
    /// The text as it will be read, while that is shown instead of it.
    preview: Option<Rc<Document>>,
    saving: save::Saving,
    waiting: save::Waiting,
    _typing: Vec<Subscription>,
}

impl Composer {
    /// Opens `draft`, saved as `id` if it was saved before. `on_server` says whether the
    /// server has a copy.
    pub(crate) fn new(
        database: PathBuf,
        accounts: Vec<Account>,
        id: Option<DraftId>,
        draft: Draft,
        on_server: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let to = filled(recipient_text(&draft.to), window, cx);
        let cc = filled(recipient_text(&draft.cc), window, cx);
        let bcc = filled(recipient_text(&draft.bcc), window, cx);
        let subject = filled(draft.subject.clone(), window, cx);
        let text = area_state(strings::TEXT_HINT, window, cx);
        text.update(cx, |area, cx| {
            area.set_value(draft.text.clone(), window, cx);
            area.set_selected_range(draft.cursor..draft.cursor, cx);
        });
        let mut typing: Vec<_> = [&to, &cc, &bcc, &subject]
            .map(|field| cx.subscribe(field, |this, _, event, cx| this.on_typed(event, cx)))
            .into();
        typing.push(cx.subscribe(&text, |this, _, event, cx| this.on_typed(event, cx)));
        Self {
            database,
            accounts,
            id,
            account: draft.account,
            from: draft.from.clone(),
            copies_shown: !draft.cc.is_empty() || !draft.bcc.is_empty(),
            saving: save::Saving::of(id.is_some() && !on_server),
            written: draft,
            to,
            cc,
            bcc,
            subject,
            text,
            preview: None,
            waiting: save::Waiting::default(),
            _typing: typing,
        }
    }

    pub(crate) fn id(&self) -> Option<DraftId> {
        self.id
    }

    /// The account it is written from.
    pub(crate) fn account(&self) -> AccountId {
        self.account
    }

    /// Takes over the accounts after one of them changed.
    pub(crate) fn follow(&mut self, accounts: &[Account], cx: &mut Context<Self>) {
        self.accounts = accounts.to_vec();
        cx.notify();
    }

    /// Puts the keyboard where writing goes on: the recipients of a new mail, else the text.
    pub(crate) fn take_keys(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.to.read(cx).value().is_empty() {
            self.to.read(cx).focus_handle(cx).focus(window, cx);
        } else {
            self.text.read(cx).focus_handle(cx).focus(window, cx);
        }
    }

    /// What is in the fields now.
    fn gather(&self, cx: &Context<Self>) -> Draft {
        let value = |field: &Entity<FieldState>| field.read(cx).value().to_string();
        let text = self.text.read(cx);
        let mut draft = Draft::new(self.account, self.from.clone());
        draft.to = typed_recipients(&value(&self.to));
        draft.cc = typed_recipients(&value(&self.cc));
        draft.bcc = typed_recipients(&value(&self.bcc));
        draft.subject = value(&self.subject);
        draft.text = text.value().to_string();
        draft.cursor = text.cursor();
        draft.thread = self.written.thread.clone();
        draft
    }

    fn on_typed(&mut self, event: &FieldEvent, cx: &mut Context<Self>) {
        if matches!(event, FieldEvent::Change) {
            self.changed(cx);
        }
        // Whether an address is marked depends on where the keyboard is.
        if matches!(event, FieldEvent::Focus | FieldEvent::Blur) {
            cx.notify();
        }
    }

    fn pick_sender(&mut self, account: AccountId, cx: &mut Context<Self>) {
        let Some(chosen) = self.accounts.iter().find(|a| a.id == account) else {
            return;
        };
        self.account = account;
        chosen.settings.address.as_str().clone_into(&mut self.from);
        self.changed(cx);
        cx.notify();
    }

    fn show_copies(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.copies_shown = true;
        self.cc.read(cx).focus_handle(cx).focus(window, cx);
        cx.notify();
    }

    fn apply(&mut self, button: Format, window: &mut Window, cx: &mut Context<Self>) {
        self.text.update(cx, |area, cx| {
            let edit = format(&area.value(), area.selected_range(), button);
            area.set_selected_range(edit.replaced, cx);
            area.replace(edit.with, window, cx);
            area.set_selected_range(edit.selected, cx);
        });
        self.text.read(cx).focus_handle(cx).focus(window, cx);
        self.changed(cx);
    }

    /// Whether an answer still ends in the mail it answers.
    fn quotes(&self, cx: &Context<Self>) -> bool {
        let answer = self.written.thread.in_reply_to.is_some();
        answer && self.preview.is_none() && without_quote(&self.text.read(cx).value()).is_some()
    }

    fn remove_quote(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.text.update(cx, |area, cx| {
            let text = area.value();
            let Some(kept) = without_quote(&text).map(str::len) else {
                return;
            };
            area.set_selected_range(kept..text.len(), cx);
            area.replace(String::new(), window, cx);
        });
        self.text.read(cx).focus_handle(cx).focus(window, cx);
        self.changed(cx);
        cx.notify();
    }

    fn toggle_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.preview.take().is_none() {
            let text = self.text.read(cx).value();
            let read = match to_html(&text) {
                Some(html) => mail_html::parse(&html),
                None => mail_html::from_plain(&text),
            };
            self.preview = Some(Rc::new(read));
        } else {
            self.text.read(cx).focus_handle(cx).focus(window, cx);
        }
        cx.notify();
    }
}

/// A field that holds `value`.
fn filled(value: String, window: &mut Window, cx: &mut Context<Composer>) -> Entity<FieldState> {
    let field = field_state("", false, window, cx);
    field.update(cx, |field, cx| field.set_value(value, window, cx));
    field
}
