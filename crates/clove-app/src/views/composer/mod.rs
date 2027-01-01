//! A mail while it is written: its fields, and saving them as they change.

mod files;
mod page;
mod recipients;
mod save;
mod sender;

use std::{path::PathBuf, rc::Rc};

use clove_core::{
    compose::{
        Draft, DraftFile, DraftId, Format, format, identities, resigned, to_html, without_quote,
    },
    mail::{Account, AccountId, Mailbox, SendSettings},
    mail_html::{self, Document},
};
use gpui_kit::{
    AppContext as _, Context, Entity, EventEmitter, Focusable as _, SharedString, Subscription,
    Window,
};

use crate::{
    components::{AreaState, FieldEvent, FieldState, area_state, field_state},
    strings,
};
use recipients::{Recipients, RecipientsChanged};

pub(crate) use save::Closed;

/// What the window has to do for a composer.
pub(crate) enum ComposerEvent {
    /// The draft or its title changed.
    Changed,
    /// The server copy is due.
    Upload(DraftId),
}

impl EventEmitter<ComposerEvent> for Composer {}

/// The written text as its recipient reads it.
pub(super) fn written(text: &str) -> Document {
    match to_html(text) {
        Some(html) => mail_html::parse(&html),
        None => mail_html::from_plain(text),
    }
}

/// The fields of one mail.
pub(crate) struct Composer {
    database: PathBuf,
    /// Every account with how it writes.
    senders: Vec<(Account, SendSettings)>,
    id: Option<DraftId>,
    /// The draft as it was last saved, to tell what changed.
    written: Draft,
    account: AccountId,
    from: String,
    choosing: sender::Choosing,
    to: Entity<Recipients>,
    cc: Entity<Recipients>,
    bcc: Entity<Recipients>,
    subject: Entity<FieldState>,
    text: Entity<AreaState>,
    copies_shown: bool,
    /// The user wants to see that an answer is still missing.
    awaits_reply: bool,
    files: Vec<DraftFile>,
    /// A file that could not be attached.
    file_trouble: Option<SharedString>,
    /// The most bytes the server of the account takes, if it said.
    limit: Option<u64>,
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
        senders: Vec<(Account, SendSettings)>,
        id: Option<DraftId>,
        draft: Draft,
        on_server: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut line = |id, label, chips: &[Mailbox]| {
            let (database, chips) = (database.clone(), chips.to_vec());
            cx.new(|cx| Recipients::new(id, label, database, chips, window, cx))
        };
        let to = line("compose-to", strings::TO, &draft.to);
        let cc = line("compose-cc", strings::CC_LABEL, &draft.cc);
        let bcc = line("compose-bcc", strings::BCC_LABEL, &draft.bcc);
        let subject = filled(draft.subject.clone(), window, cx);
        let text = area_state(strings::TEXT_HINT, window, cx);
        text.update(cx, |area, cx| {
            area.set_value(draft.text.clone(), window, cx);
            area.set_selected_range(draft.cursor..draft.cursor, cx);
        });
        let mut typing: Vec<_> = [&to, &cc, &bcc]
            .map(|line| {
                cx.subscribe(line, |this: &mut Self, _, _: &RecipientsChanged, cx| {
                    this.changed(cx);
                })
            })
            .into();
        typing.push(cx.subscribe(&subject, |this, _, event, cx| this.on_typed(event, cx)));
        typing.push(cx.subscribe(&text, |this, _, event, cx| this.on_typed(event, cx)));
        Self {
            limit: files::size_limit(&database, draft.account),
            files: draft.files.clone(),
            file_trouble: None,
            database,
            senders,
            id,
            account: draft.account,
            from: draft.from.clone(),
            choosing: sender::Choosing::default(),
            copies_shown: !draft.cc.is_empty() || !draft.bcc.is_empty(),
            saving: save::Saving::of(id.is_some() && !on_server),
            awaits_reply: draft.awaits_reply,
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

    /// Takes over the accounts after one of them changed. A sender address that is gone
    /// gives way to the one of the account itself.
    pub(crate) fn follow(
        &mut self,
        senders: &[(Account, SendSettings)],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.senders = senders.to_vec();
        // An open choice would still offer the old addresses.
        self.choosing.menu = None;
        let known = identities(self.senders.iter().map(|(a, s)| (a, s)))
            .iter()
            .any(|one| one.account == self.account && one.address == self.from);
        let own = self.senders.iter().find(|(a, _)| a.id == self.account);
        if let Some(own) = own.filter(|_| !known) {
            let address = own.0.settings.address.as_str().to_owned();
            self.pick_sender(self.account, address, window, cx);
        }
        cx.notify();
    }

    /// Puts the keyboard where writing goes on: the recipients of a new mail, else the text.
    pub(crate) fn take_keys(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.to.read(cx).is_empty(cx) {
            self.to.update(cx, |to, cx| to.take_keys(window, cx));
        } else {
            self.text.read(cx).focus_handle(cx).focus(window, cx);
        }
    }

    /// What is in the fields now.
    pub(crate) fn gather(&self, cx: &Context<Self>) -> Draft {
        let value = |field: &Entity<FieldState>| field.read(cx).value().to_string();
        let text = self.text.read(cx);
        let mut draft = Draft::new(self.account, self.from.clone());
        draft.to = self.to.read(cx).value(cx);
        draft.cc = self.cc.read(cx).value(cx);
        draft.bcc = self.bcc.read(cx).value(cx);
        draft.subject = value(&self.subject);
        draft.text = text.value().to_string();
        draft.cursor = text.cursor();
        draft.thread = self.written.thread.clone();
        draft.files.clone_from(&self.files);
        draft.awaits_reply = self.awaits_reply;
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

    /// The signature of the account that writes now.
    fn signature(&self) -> String {
        let own = self.senders.iter().find(|(a, _)| a.id == self.account);
        own.map_or_else(String::new, |(_, send)| send.signature.clone())
    }

    /// Writes from this address, with the signature of its account.
    fn pick_sender(
        &mut self,
        account: AccountId,
        from: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let old = self.signature();
        (self.account, self.from) = (account, from);
        self.limit = files::size_limit(&self.database, account);
        let new = self.signature();
        self.text.update(cx, |area, cx| {
            if let Some(text) = resigned(&area.value(), &old, &new) {
                let cursor = text.floor_char_boundary(area.cursor());
                area.set_value(text, window, cx);
                area.set_selected_range(cursor..cursor, cx);
            }
        });
        self.changed(cx);
        cx.notify();
    }

    fn show_copies(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.copies_shown = true;
        self.cc.update(cx, |cc, cx| cc.take_keys(window, cx));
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

    /// Ctrl+B: bold where the text of the mail is written, nothing in the other fields.
    fn bold(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let writing = self.text.read(cx).focus_handle(cx).is_focused(window);
        if writing && self.preview.is_none() {
            self.apply(Format::Bold, window, cx);
        }
    }

    fn toggle_awaits(&mut self, cx: &mut Context<Self>) {
        self.awaits_reply = !self.awaits_reply;
        self.changed(cx);
        cx.notify();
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
            let read = written(&text);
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
