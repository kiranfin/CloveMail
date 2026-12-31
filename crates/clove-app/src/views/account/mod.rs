//! The dialog that adds an address, and changes or removes a saved one. It asks the server
//! before it says that something may be saved, and leaves the saving to the window.

mod form;
mod microsoft;
mod sender;
mod submit;
mod trouble;

pub(super) use trouble::connect_text;

use std::sync::Arc;

use clove_core::mail::{
    Account, AccountSettings, AddressColor, AddressSymbol, EmailAddress, Preset, Provider,
    SendSettings, SignIn, Tls, preset_for,
};
use gpui_kit::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, Subscription, Task, Window,
};

use crate::{
    accounts::{BookError, NewSecret},
    components::{FieldEvent, FieldState, field_state},
    services::Servers,
    strings::{self, Text},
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
    },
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
    _listening: Vec<Subscription>,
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
            microsoft: microsoft::Microsoft::default(),
            removing: None,
            trouble: None,
            trouble_place: None,
            running: None,
            _listening: listening,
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

    /// What is known about the typed address.
    fn preset(&self, cx: &Context<Self>) -> Option<Preset> {
        let typed = text(&self.fields.address, cx);
        EmailAddress::parse(&typed)
            .ok()
            .map(|address| preset_for(&address))
    }

    /// Server fields are folded away as long as they are known to be right.
    fn server_shown(&self, cx: &Context<Self>) -> bool {
        let guessed = matches!(
            self.preset(cx),
            Some(Preset::Password {
                provider: Provider::Other,
                ..
            })
        );
        !self.uses_microsoft(cx) && self.server_open.unwrap_or(guessed)
    }

    /// Fills in the server and the user name for the address, where the user has not.
    fn follow_preset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = text(&self.fields.address, cx);
        let Ok(address) = EmailAddress::parse(&typed) else {
            return;
        };
        if !self.own_user {
            put(&self.fields.user.clone(), address.as_str(), window, cx);
        }
        self.follow_sending_preset(&address, window, cx);
        let Preset::Password { server, .. } = preset_for(&address) else {
            return;
        };
        if !self.own_server {
            self.tls = server.tls;
            put(&self.fields.host.clone(), &server.host, window, cx);
            put(
                &self.fields.port.clone(),
                &server.port.to_string(),
                window,
                cx,
            );
        }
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
        self.microsoft.chosen = settings.sign_in == SignIn::Microsoft;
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
