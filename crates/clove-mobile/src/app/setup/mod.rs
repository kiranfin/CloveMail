//! Adding an address, one question per page, and giving a saved one a new password. The
//! server is asked before anything is saved.

mod check;
mod name;
mod pages;
mod parts;

use clove_core::mail::{Account, AccountId, AddressColor, AddressSymbol, Provider, Tls};
use clove_flow::trouble::Field;
use clove_ui::{
    components::{FieldEvent, FieldState, field_state},
    strings::{self, Text},
};
use gpui_kit::{Context, Entity, Subscription, Task, Window};

use super::Phone;
use crate::nav::{Page, Step};

/// The fields of all pages.
struct Fields {
    address: Entity<FieldState>,
    password: Entity<FieldState>,
    name: Entity<FieldState>,
    host: Entity<FieldState>,
    port: Entity<FieldState>,
    user: Entity<FieldState>,
    smtp_host: Entity<FieldState>,
    smtp_port: Entity<FieldState>,
}

/// What was typed and picked so far.
pub(super) struct Setup {
    fields: Fields,
    /// The provider picked by hand, `None` to find it from the address.
    chosen: Option<Provider>,
    tls: Tls,
    smtp_tls: Tls,
    shown_password: bool,
    /// What went wrong, and at which field.
    trouble: Option<(Option<Field>, Text)>,
    /// Whether it was the server for sending.
    sending_failed: bool,
    /// The server being asked; dropped, its answer is ignored.
    running: Option<Task<()>>,
    /// The saved address that gets a new password.
    editing: Option<AccountId>,
    /// The address that was just added and is being named.
    added: Option<Account>,
    color: AddressColor,
    symbol: AddressSymbol,
    _listening: Vec<Subscription>,
}

impl Setup {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Phone>) -> Self {
        let fields = Fields {
            address: field_state("name@example.org", false, window, cx),
            password: field_state(strings::PASSWORD, true, window, cx),
            name: field_state(strings::NAME_HINT, false, window, cx),
            host: field_state("imap.example.org", false, window, cx),
            port: field_state("993", false, window, cx),
            user: field_state("", false, window, cx),
            smtp_host: field_state("smtp.example.org", false, window, cx),
            smtp_port: field_state("587", false, window, cx),
        };
        let listening = [
            &fields.address,
            &fields.password,
            &fields.host,
            &fields.port,
            &fields.user,
            &fields.smtp_host,
            &fields.smtp_port,
        ]
        .map(|state| {
            cx.subscribe_in(state, window, |this, _, event, window, cx| match event {
                // What was said about the old input no longer holds.
                FieldEvent::Change => {
                    this.setup.trouble = None;
                    this.setup.drop_check();
                    cx.notify();
                }
                FieldEvent::PressEnter { .. } => this.next_step(window, cx),
                _ => {}
            })
        });
        Self {
            fields,
            chosen: None,
            tls: Tls::default(),
            smtp_tls: Tls::StartTls,
            shown_password: false,
            trouble: None,
            sending_failed: false,
            running: None,
            editing: None,
            added: None,
            color: AddressColor::default(),
            symbol: AddressSymbol::default(),
            _listening: listening.into(),
        }
    }

    /// Stops listening for the answer of a server.
    pub(super) fn drop_check(&mut self) {
        self.running = None;
    }

    pub(super) fn chosen(&self) -> Option<Provider> {
        self.chosen
    }
}

fn typed(state: &Entity<FieldState>, cx: &Context<Phone>) -> String {
    state.read(cx).value().to_string()
}

fn put(state: &Entity<FieldState>, text: &str, window: &mut Window, cx: &mut Context<Phone>) {
    let text = text.to_owned();
    state.update(cx, |field, cx| field.set_value(text, window, cx));
}

impl Phone {
    /// A tap that starts adding an address.
    pub(super) fn add_address(cx: &Context<Self>) -> clove_ui::components::phone::Tap {
        Self::tap(cx, |this, window, cx| this.start_setup(None, window, cx))
    }

    /// Asks for the password of a saved address anew.
    pub(super) fn change_password(
        &mut self,
        id: AccountId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.start_setup(Some(id), window, cx);
    }

    fn start_setup(
        &mut self,
        editing: Option<AccountId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let fields = &self.setup.fields;
        let all = [
            &fields.address,
            &fields.password,
            &fields.name,
            &fields.host,
            &fields.port,
            &fields.user,
            &fields.smtp_host,
            &fields.smtp_port,
        ]
        .map(Clone::clone);
        for state in all {
            put(&state, "", window, cx);
        }
        let used: Vec<AddressColor> = self
            .book
            .accounts()
            .iter()
            .map(|account| account.settings.color)
            .collect();
        self.setup.chosen = None;
        self.setup.trouble = None;
        self.setup.running = None;
        self.setup.editing = editing;
        self.setup.added = None;
        self.setup.color = AddressColor::next_free(&used);
        self.setup.symbol = AddressSymbol::default();
        let before = self.nav.page().clone();
        self.nav.leave_setup();
        let first = if editing.is_some() {
            Step::Password
        } else {
            Step::Address
        };
        self.nav.open(Page::Setup(first));
        self.arrive(&before, window, cx);
    }

    /// Goes on from the page that is shown, as its main button does.
    pub(super) fn next_step(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.setup.running.is_some() {
            return;
        }
        match self.nav.page() {
            Page::Setup(Step::Address) => self.take_address(window, cx),
            Page::Setup(Step::Password) => self.take_password(window, cx),
            Page::Setup(Step::Server) => self.check(window, cx),
            Page::Setup(Step::Name) => self.take_name(window, cx),
            _ => {}
        }
    }

    pub(super) fn choose_provider(
        &mut self,
        provider: Provider,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.setup.chosen = Some(provider);
        self.setup.trouble = None;
        self.nav.sheet = None;
        window.focus(&self.focus, cx);
        self.changed(cx);
    }
}
