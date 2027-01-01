//! The dialog that adds an address, and changes or removes a saved one. It asks the server
//! before it says that something may be saved, and leaves the saving to the window.

mod folders;
mod form;
mod microsoft;
mod provider;
mod rules;
mod sender;
mod submit;
mod trouble;

pub(super) use folders::Looks;
pub(super) use trouble::connect_text;

use std::sync::Arc;

use clove_core::mail::{
    Account, AccountId, AccountSettings, AddressColor, AddressSymbol, FolderId, SendSettings, Tls,
};
use gpui_kit::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, Subscription, Task, Window,
};

use crate::{
    accounts::{BookError, NewSecret},
    components::{FieldEvent, FieldState, field_state},
    services::Servers,
    strings::{self, Text},
    views::{
        rules::{RuleAsked, RulesPage},
        shell::FolderTask,
    },
};

/// What the dialog asks the window to do.
pub(super) enum AccountEvent {
    /// Close it and change nothing.
    Cancel,
    /// Save these settings. Without a secret the saved one stays.
    Save {
        settings: Box<AccountSettings>,
        send: Box<SendSettings>,
        secret: Option<NewSecret>,
        /// What was checked and starred on the tab of the folders.
        looks: Looks,
    },
    /// Do something with a folder at once, in a dialog of its own.
    Folder(FolderTask, Option<FolderId>),
    /// Put the first folder where the second one stands, at once.
    Order(FolderId, FolderId),
    /// Write or copy a rule, in a dialog of its own.
    Rules(RuleAsked),
    /// Remove the address it was opened for. `forget` also takes back what the spam filter
    /// learned from it.
    Remove { forget: bool },
}

/// The fields that are typed into.
struct Fields {
    address: Entity<FieldState>,
    password: Entity<FieldState>,
    name: Entity<FieldState>,
    host: Entity<FieldState>,
    port: Entity<FieldState>,
    user: Entity<FieldState>,
}

/// Which field a message is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Address,
    Password,
    Host,
    Port,
    User,
    Alias,
    SmtpHost,
    SmtpPort,
}

/// What is in a field.
fn text(state: &Entity<FieldState>, cx: &Context<AccountDialog>) -> String {
    state.read(cx).value().to_string()
}

/// Writes into a field without it counting as typed.
fn put(
    state: &Entity<FieldState>,
    text: &str,
    window: &mut Window,
    cx: &mut Context<AccountDialog>,
) {
    let text = text.to_owned();
    state.update(cx, |field, cx| field.set_value(text, window, cx));
}

/// The dialog.
pub(super) struct AccountDialog {
    /// The saved address that is changed with how it writes, `None` for a new one.
    editing: Option<(Account, SendSettings)>,
    /// The other addresses, so that none is added twice.
    others: Vec<AccountSettings>,
    servers: Arc<dyn Servers>,
    focus: FocusHandle,
    fields: Fields,
    sending: sender::SendFields,
    color: AddressColor,
    symbol: AddressSymbol,
    tls: Tls,
    /// Whether the user wrote the server or the user name, which a preset then leaves.
    own_server: bool,
    own_user: bool,
    /// The server fields are folded in or out as the user last chose.
    server_open: Option<bool>,
    provider: provider::ProviderPick,
    folders: folders::FolderTab,
    /// The page of the rules of a saved address.
    rules: Option<Entity<RulesPage>>,
    microsoft: microsoft::Microsoft,
    /// The question before removing, while it is on screen: whether what the spam filter
    /// learned from the address goes with it.
    removing: Option<bool>,
    /// What went wrong, and at which field.
    trouble: Option<(Option<Field>, Text)>,
    /// Said before what went wrong, to tell which server it was.
    trouble_place: Option<Text>,
    /// The server being asked; dropped, its answer is ignored.
    running: Option<Task<()>>,
    listening: Vec<Subscription>,
}

impl EventEmitter<AccountEvent> for AccountDialog {}

impl AccountDialog {
    /// A dialog for a new address, or for `editing`. `others` are all the other ones.
    pub(super) fn new(
        editing: Option<(Account, SendSettings)>,
        others: Vec<AccountSettings>,
        servers: Arc<dyn Servers>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let fields = Fields {
            address: field_state("name@example.org", false, window, cx),
            password: field_state("", true, window, cx),
            name: field_state(strings::NAME_HINT, false, window, cx),
            host: field_state("imap.example.org", false, window, cx),
            port: field_state("993", false, window, cx),
            user: field_state("", false, window, cx),
        };
        let sending = sender::SendFields::new(window, cx);
        let mut listening = Self::listen(&fields, window, cx);
        listening.extend(sending.listen(window, cx));
        let used: Vec<AddressColor> = others.iter().map(|other| other.color).collect();
        let mut this = Self {
            others,
            servers,
            focus: cx.focus_handle(),
            color: AddressColor::next_free(&used),
            symbol: AddressSymbol::default(),
            tls: Tls::default(),
            own_server: false,
            own_user: false,
            server_open: None,
            provider: provider::ProviderPick::new(None),
            folders: folders::FolderTab::default(),
            rules: None,
            microsoft: microsoft::Microsoft::default(),
            removing: None,
            trouble: None,
            trouble_place: None,
            running: None,
            listening,
            fields,
            sending,
            editing: None,
        };
        if let Some((account, send)) = editing {
            this.fill(account, send, window, cx);
        } else {
            put(&this.fields.port.clone(), "993", window, cx);
            this.put_server(None, window, cx);
        }
        this.focus.focus(window, cx);
        this
    }

    /// The saved address the dialog is about.
    pub(super) fn edited(&self) -> Option<AccountId> {
        self.editing.as_ref().map(|(account, _)| account.id)
    }

    /// Says that the saved address sends through Microsoft Graph.
    pub(super) fn sending_by_graph(mut self, by_graph: bool) -> Self {
        self.microsoft.by_graph = by_graph;
        self
    }

    /// Shows why the window could not save or remove.
    pub(super) fn fail(&mut self, error: BookError, cx: &mut Context<Self>) {
        let text = match error {
            BookError::Password => strings::VAULT_FAILED,
            BookError::Database => strings::DATABASE_FAILED,
        };
        self.removing = None;
        self.trouble = Some((None, text));
        cx.notify();
    }

    fn listen(fields: &Fields, window: &mut Window, cx: &mut Context<Self>) -> Vec<Subscription> {
        let all = [
            (Some(Field::Address), &fields.address),
            (Some(Field::Password), &fields.password),
            (None, &fields.name),
            (Some(Field::Host), &fields.host),
            (Some(Field::Port), &fields.port),
            (Some(Field::User), &fields.user),
        ];
        all.map(|(field, state)| {
            cx.subscribe_in(
                state,
                window,
                move |this, _, event, window, cx| match event {
                    FieldEvent::Change => this.changed(field, window, cx),
                    FieldEvent::PressEnter { .. } => this.submit(cx),
                    _ => {}
                },
            )
        })
        .into()
    }

    /// Something was typed: what was said about the old input no longer holds.
    fn changed(&mut self, field: Option<Field>, window: &mut Window, cx: &mut Context<Self>) {
        // The name does not matter to the server.
        if field.is_some() {
            self.running = None;
        }
        self.trouble = None;
        match field {
            Some(Field::SmtpHost | Field::SmtpPort) => self.own_sending_server(),
            Some(Field::Address) => {
                // Another address needs another login.
                self.microsoft = microsoft::Microsoft {
                    by_graph: self.microsoft.by_graph,
                    ..Default::default()
                };
                self.follow_preset(window, cx);
            }
            Some(Field::Host | Field::Port) => self.own_server = true,
            Some(Field::User) => self.own_user = true,
            _ => {}
        }
        cx.notify();
    }

    /// Takes over a saved account. Its server and user are its own from the start.
    fn fill(
        &mut self,
        account: Account,
        send: SendSettings,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let settings = &account.settings;
        let fields = &self.fields;
        let values = [
            (&fields.address, settings.address.as_str().to_owned()),
            (&fields.name, settings.name.clone()),
            (&fields.host, settings.server.host.clone()),
            (&fields.port, settings.server.port.to_string()),
            (&fields.user, settings.user.clone()),
        ];
        for (state, value) in values {
            put(&state.clone(), &value, window, cx);
        }
        self.color = settings.color;
        self.symbol = settings.symbol;
        self.tls = settings.server.tls;
        let picked = provider::ProviderPick::of_saved(settings);
        self.provider = provider::ProviderPick::new(picked);
        self.own_server = true;
        self.own_user = true;
        self.fill_sending(&account, &send, window, cx);
        self.editing = Some((account, send));
    }

    /// The other way of securing brings its usual port, unless another one was typed.
    fn set_tls(&mut self, tls: Tls, window: &mut Window, cx: &mut Context<Self>) {
        let port = text(&self.fields.port, cx);
        if port == self.tls.imap_port().to_string() {
            let usual = tls.imap_port().to_string();
            put(&self.fields.port.clone(), &usual, window, cx);
        }
        self.tls = tls;
        self.own_server = true;
        self.running = None;
        cx.notify();
    }
}

impl Focusable for AccountDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
