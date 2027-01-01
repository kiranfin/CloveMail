//! What the dialog asks about writing mails: the name, signature and aliases of the sender,
//! and the server that takes the mails.

use clove_core::mail::{
    Account, AccountError, AccountSettings, EmailAddress, SendSettings, Server, SignIn, Tls,
    clean_name, microsoft_servers, parse_aliases, sending_server,
};
use gpui_kit::{
    AnyElement, Context, Entity, IntoElement as _, ParentElement as _, Styled as _, Subscription,
    Window, div, px,
};

use super::{AccountDialog, Field, put, text};
use crate::{
    components::{
        AreaState, FieldEvent, FieldState, GroupHeading, Segmented, TextArea, TextField,
        area_state, field_state, form_block,
    },
    strings::{self, Text},
    theme,
};

/// The fields about writing.
pub(super) struct SendFields {
    name: Entity<FieldState>,
    signature: Entity<AreaState>,
    aliases: Entity<FieldState>,
    host: Entity<FieldState>,
    port: Entity<FieldState>,
    tls: Tls,
    /// Whether the user wrote the server, which a preset then leaves.
    own_server: bool,
    /// The sender group is folded out.
    open: bool,
}

impl SendFields {
    pub(super) fn new(window: &mut Window, cx: &mut Context<AccountDialog>) -> Self {
        Self {
            name: field_state("", false, window, cx),
            signature: area_state(strings::SIGNATURE, window, cx),
            aliases: field_state("info@example.org", false, window, cx),
            host: field_state("smtp.example.org", false, window, cx),
            port: field_state("587", false, window, cx),
            tls: Tls::StartTls,
            own_server: false,
            open: false,
        }
    }

    pub(super) fn listen(
        &self,
        window: &mut Window,
        cx: &mut Context<AccountDialog>,
    ) -> Vec<Subscription> {
        let fields = [
            (None, &self.name),
            (Some(Field::Alias), &self.aliases),
            (Some(Field::SmtpHost), &self.host),
            (Some(Field::SmtpPort), &self.port),
        ];
        fields
            .map(|(field, state)| {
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
}

/// The server a saved account sends through: its own, else the one of its provider.
pub(super) fn known_server(account: &Account, send: &SendSettings) -> Option<Server> {
    let preset = || sending_server(&account.settings.address);
    send.server.clone().or_else(preset)
}

impl AccountDialog {
    /// Somebody typed into the field of the sending server.
    pub(super) fn own_sending_server(&mut self) {
        self.sending.own_server = true;
    }

    pub(super) fn put_server(
        &mut self,
        server: Option<&Server>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let tls = server.map_or(Tls::StartTls, |server| server.tls);
        let host = server.map_or("", |server| server.host.as_str());
        let port = server.map_or_else(|| tls.smtp_port(), |server| server.port);
        self.sending.tls = tls;
        put(&self.sending.host.clone(), host, window, cx);
        put(&self.sending.port.clone(), &port.to_string(), window, cx);
    }

    /// Fills in the sending server of the provider, where the user has not.
    pub(super) fn follow_sending_preset(
        &mut self,
        server: Option<&Server>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.sending.own_server {
            self.put_server(server, window, cx);
        }
    }

    /// Lets the next preset fill in the sending server, also over a typed one.
    pub(super) fn leave_sending_to_preset(&mut self) {
        self.sending.own_server = false;
    }

    /// Takes over what a saved account writes with.
    pub(super) fn fill_sending(
        &mut self,
        account: &Account,
        send: &SendSettings,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let aliases: Vec<&str> = send.aliases.iter().map(EmailAddress::as_str).collect();
        put(&self.sending.name.clone(), &send.sender_name, window, cx);
        put(
            &self.sending.aliases.clone(),
            &aliases.join(", "),
            window,
            cx,
        );
        let signature = send.signature.clone();
        self.sending
            .signature
            .update(cx, |area, cx| area.set_value(signature, window, cx));
        self.put_server(known_server(account, send).as_ref(), window, cx);
        self.sending.own_server = true;
    }

    /// The other way of securing brings its usual port, unless another one was typed.
    fn set_sending_tls(&mut self, tls: Tls, window: &mut Window, cx: &mut Context<Self>) {
        if text(&self.sending.port, cx) == self.sending.tls.smtp_port().to_string() {
            let usual = tls.smtp_port().to_string();
            put(&self.sending.port.clone(), &usual, window, cx);
        }
        self.sending.tls = tls;
        self.sending.own_server = true;
        self.running = None;
        cx.notify();
    }

    /// The sending server as typed, `None` while no name stands there.
    fn typed_server(&self, cx: &Context<Self>) -> Result<Option<Server>, AccountError> {
        let host = text(&self.sending.host, cx).trim().to_ascii_lowercase();
        if host.is_empty() {
            return Ok(None);
        }
        let port = text(&self.sending.port, cx).trim().parse();
        let server = Server {
            host,
            port: port.map_err(|_| AccountError::Port)?,
            tls: self.sending.tls,
        };
        server.check()?;
        Ok(Some(server))
    }

    /// How the account shall write, or which field cannot be used.
    pub(super) fn typed_sending(
        &self,
        settings: &AccountSettings,
        cx: &Context<Self>,
    ) -> Result<SendSettings, (Option<Field>, Text)> {
        let server = if settings.sign_in == SignIn::Microsoft {
            Some(microsoft_servers(&settings.address).1)
        } else {
            self.typed_server(cx).map_err(|error| match error {
                AccountError::Port => (Some(Field::SmtpPort), strings::WRONG_PORT),
                _ => (Some(Field::SmtpHost), strings::WRONG_HOST),
            })?
        };
        let aliases = parse_aliases(&text(&self.sending.aliases, cx), &settings.address)
            .map_err(|_| (Some(Field::Alias), strings::WRONG_ALIAS))?;
        let signature = self.sending.signature.read(cx).value();
        Ok(SendSettings {
            sender_name: clean_name(&text(&self.sending.name, cx)),
            signature: signature.replace("\r\n", "\n").trim_end().to_owned(),
            aliases,
            server,
        })
    }

    /// Whether the typed sending server differs from the one the account uses now.
    pub(super) fn sending_changed(&self, cx: &Context<Self>) -> bool {
        let before = self
            .editing
            .as_ref()
            .and_then(|(account, send)| known_server(account, send));
        // Microsoft has fixed servers, whatever stands in the fields.
        !self.uses_microsoft(cx) && self.typed_server(cx).is_ok_and(|now| now != before)
    }

    /// Unfolds the sender group, to show what is wrong in it.
    pub(super) fn show_sender(&mut self) {
        self.sending.open = true;
    }

    pub(super) fn sender_fields(&self, cx: &mut Context<Self>) -> AnyElement {
        let this = cx.entity().downgrade();
        let open = self.sending.open;
        let heading =
            GroupHeading::new("account-sender", strings::SENDER, !open, move |_, _, cx| {
                // The dialog is closing if it is gone.
                let _ = this.update(cx, |this, cx| {
                    this.sending.open = !open;
                    cx.notify();
                });
            });
        let block = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(10.))
            .child(heading);
        if !open {
            return block.into_any_element();
        }
        let fields = &self.sending;
        let name = TextField::new("account-sender-name", strings::SENDER_NAME, &fields.name)
            .note(strings::SENDER_NAME_NOTE)
            .in_row();
        let theme = theme::current(cx);
        let signature = div()
            .h(px(96.))
            .rounded(px(theme.radii.control))
            .border_1()
            .border_color(theme.colors.line)
            .child(
                TextArea::new("account-signature", strings::SIGNATURE, &fields.signature)
                    .tab_leaves(),
            );
        let aliases = TextField::new("account-aliases", strings::ALIASES, &fields.aliases)
            .wrong(self.wrong(Field::Alias))
            .note(strings::ALIASES_NOTE)
            .in_row();
        block
            .child(name)
            .child(form_block(strings::SIGNATURE, signature))
            .child(aliases)
            .into_any_element()
    }

    /// The server for sending, below the one for receiving.
    pub(super) fn sending_server_fields(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let this = cx.entity().downgrade();
        let fields = &self.sending;
        let host = TextField::new("account-smtp-host", strings::SMTP_HOST, &fields.host)
            .wrong(self.wrong(Field::SmtpHost))
            .note(strings::SMTP_NOTE)
            .in_row();
        let port = TextField::new("account-smtp-port", strings::SMTP_PORT, &fields.port)
            .wrong(self.wrong(Field::SmtpPort))
            .in_row();
        let ways = [(Tls::Direct, "TLS"), (Tls::StartTls, "STARTTLS")];
        let security = Segmented::new(
            "account-smtp-tls",
            &ways,
            fields.tls,
            move |tls, window, cx| {
                let _ = this.update(cx, |this, cx| this.set_sending_tls(tls, window, cx));
            },
        );
        vec![
            host.into_any_element(),
            port.into_any_element(),
            form_block(strings::SMTP_SECURITY, div().flex().child(security)),
        ]
    }
}
