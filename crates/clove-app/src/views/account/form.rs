//! What the dialog looks like.

use clove_core::mail::{AddressColor, AddressSymbol, Preset, Provider, Tls};
use gpui_kit::{
    AnyElement, App, Context, IntoElement, ParentElement as _, Render, Styled as _, WeakEntity,
    Window, div, px,
};

use super::{AccountDialog, AccountEvent, Field};
use crate::{
    components::{
        ActionButton, ButtonKind, CheckRow, Dialog, GroupHeading, MessageKind, Segmented,
        TextField, Tile, Tiles, address_color, address_mark, announced, form_block, form_row,
        message, said, swatch,
    },
    strings,
};

/// Room for a label and a field.
const WIDTH: f32 = 540.;

/// A handler that calls `act` on the dialog, if it still exists.
fn on_dialog(
    dialog: &WeakEntity<AccountDialog>,
    act: impl Fn(&mut AccountDialog, &mut Window, &mut Context<AccountDialog>) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let dialog = dialog.clone();
    move |window, cx| {
        // The dialog is closing if it is gone; then there is nothing to do.
        let _ = dialog.update(cx, |this, cx| act(this, window, cx));
    }
}

/// A button of the dialog.
fn button(
    id: &'static str,
    label: strings::Text,
    kind: ButtonKind,
    click: impl Fn(&mut Window, &mut App) + 'static,
) -> ActionButton {
    ActionButton::new(id, label, kind).on_click(move |_, window, cx| click(window, cx))
}

/// The way to removing the address, below the form.
fn remove_link(cx: &mut Context<AccountDialog>) -> AnyElement {
    let this = cx.entity().downgrade();
    let ask = on_dialog(&this, |this, _, cx| {
        this.removing = Some(false);
        this.running = None;
        cx.notify();
    });
    let ask = button(
        "account-remove",
        strings::REMOVE_ADDRESS,
        ButtonKind::SecondaryDanger,
        ask,
    );
    div().flex().flex_shrink_0().child(ask).into_any_element()
}

impl Render for AccountDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match self.removing {
            Some(forget) => self.removal(forget, cx),
            None => self.form(cx),
        }
    }
}

impl AccountDialog {
    fn form(&self, cx: &mut Context<Self>) -> AnyElement {
        let this = cx.entity().downgrade();
        let cancel = on_dialog(&this, |_, _, cx| cx.emit(AccountEvent::Cancel));
        let title = if self.editing.is_some() {
            strings::EDIT_ADDRESS
        } else {
            strings::ADD_ADDRESS_HINT
        };
        let label = if self.checking() {
            strings::CHECKING
        } else if self.waiting_for_browser() {
            strings::WAITING_FOR_BROWSER
        } else if self.must_sign_in(cx) && !self.cannot_sign_in(cx) {
            strings::SIGN_IN
        } else if self.needs_check(cx) {
            strings::CHECK_AND_SAVE
        } else {
            strings::SAVE
        };
        let save = on_dialog(&this, |this, _, cx| this.submit(cx));
        let save = button("account-save", label, ButtonKind::Primary, save)
            .enabled(!self.checking() && !self.waiting_for_browser() && !self.cannot_sign_in(cx));
        let leave = on_dialog(&this, |_, _, cx| cx.emit(AccountEvent::Cancel));
        let leave = button(
            "account-cancel",
            strings::CANCEL,
            ButtonKind::Secondary,
            leave,
        );
        let mut dialog = Dialog::new(title, &self.focus, cancel)
            .width(WIDTH)
            .child(self.login_fields(cx));
        // Right below the login, where it is seen without scrolling.
        if let Some((_, text)) = self.trouble {
            let mut detail: Vec<AnyElement> = self
                .trouble_place
                .into_iter()
                .chain([text])
                .map(|line| announced(said(line)).into_any_element())
                .collect();
            detail.extend(self.trouble_help(cx));
            let heading = strings::NOT_SAVED;
            dialog = dialog.child(message(MessageKind::Warning, heading, detail, cx));
        }
        if let Some(help) = self.help(cx) {
            dialog = dialog.child(help);
        }
        dialog = dialog
            .child(self.mark_fields(cx))
            .child(self.sender_fields(cx));
        if !self.uses_microsoft(cx) {
            dialog = dialog.child(self.server_fields(cx));
        }
        if self.editing.is_some() {
            dialog = dialog.child(remove_link(cx));
        }
        dialog.buttons([save, leave]).into_any_element()
    }

    pub(super) fn wrong(&self, field: Field) -> bool {
        matches!(self.trouble, Some((Some(at), _)) if at == field)
    }

    fn login_fields(&self, cx: &mut Context<Self>) -> AnyElement {
        let fields = &self.fields;
        let address = TextField::new("account-address", strings::ADDRESS, &fields.address)
            .wrong(self.wrong(Field::Address))
            .in_row();
        let password = TextField::new("account-password", strings::PASSWORD, &fields.password)
            .wrong(self.wrong(Field::Password))
            .in_row();
        let password = if self.editing.is_some() {
            password.note(strings::PASSWORD_KEPT)
        } else {
            password
        };
        let name = TextField::new("account-name", strings::NAME, &fields.name).in_row();
        let password = (!self.uses_microsoft(cx)).then_some(password);
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(10.))
            .child(address)
            .children(password)
            .child(name)
            .children(self.login_link(cx))
            .into_any_element()
    }

    /// What the provider of the typed address needs, if anything.
    fn help(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.uses_microsoft(cx) {
            return Some(self.microsoft_help(cx));
        }
        let Preset::Password { provider, .. } = self.preset(cx)? else {
            return None;
        };
        let (heading, detail) = match provider {
            Provider::Gmx => (strings::GMX_HELP, strings::IMAP_HELP),
            Provider::WebDe => (strings::WEBDE_HELP, strings::IMAP_HELP),
            Provider::Gmail => (strings::GMAIL_HELP, strings::APP_PASSWORD_HELP),
            Provider::Other => return None,
        };
        let detail = said(detail).into_any_element();
        Some(message(MessageKind::Question, heading, vec![detail], cx))
    }

    fn mark_fields(&self, cx: &mut Context<Self>) -> AnyElement {
        let this = cx.entity().downgrade();
        let signs = AddressSymbol::ALL.map(|symbol| Tile {
            label: strings::symbol(symbol).into(),
            picture: address_mark(symbol, self.color, cx).into_any_element(),
        });
        let chosen = AddressSymbol::ALL.iter().position(|&s| s == self.symbol);
        let dialog = this.clone();
        let signs = Tiles::new("account-sign", signs.into(), chosen.unwrap_or(0), {
            move |index, _, cx| {
                let _ = dialog.update(cx, |this, cx| {
                    this.symbol = AddressSymbol::ALL[index];
                    cx.notify();
                });
            }
        });
        let colors = AddressColor::ALL.map(|color| Tile {
            label: strings::color_name(color).into(),
            picture: swatch(address_color(color, cx)),
        });
        let chosen = AddressColor::ALL.iter().position(|&c| c == self.color);
        let colors = Tiles::new("account-color", colors.into(), chosen.unwrap_or(0), {
            move |index, _, cx| {
                let _ = this.update(cx, |this, cx| {
                    this.color = AddressColor::ALL[index];
                    cx.notify();
                });
            }
        });
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(6.))
            .child(form_row(strings::SYMBOL, signs))
            .child(form_row(strings::COLOR, colors))
            .into_any_element()
    }

    fn server_fields(&self, cx: &mut Context<Self>) -> AnyElement {
        let this = cx.entity().downgrade();
        let shown = self.server_shown(cx);
        let toggle = on_dialog(&this, move |this, _, cx| {
            this.server_open = Some(!shown);
            cx.notify();
        });
        let heading = GroupHeading::new(
            "account-server",
            strings::SERVER_SETTINGS,
            !shown,
            move |_, window, cx| toggle(window, cx),
        );
        let block = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(10.))
            .child(heading);
        if !shown {
            return block.into_any_element();
        }
        let fields = &self.fields;
        let field = |id, label: strings::Text, state, at| {
            TextField::new(id, label, state)
                .wrong(self.wrong(at))
                .in_row()
        };
        let ways = [(Tls::Direct, "TLS"), (Tls::StartTls, "STARTTLS")];
        let security = Segmented::new("account-tls", &ways, self.tls, move |tls, window, cx| {
            let _ = this.update(cx, |this, cx| this.set_tls(tls, window, cx));
        });
        block
            .child(field(
                "account-host",
                strings::HOST,
                &fields.host,
                Field::Host,
            ))
            .child(field(
                "account-port",
                strings::PORT,
                &fields.port,
                Field::Port,
            ))
            .child(form_block(strings::SECURITY, div().flex().child(security)))
            .child(field(
                "account-user",
                strings::USER,
                &fields.user,
                Field::User,
            ))
            .children(self.sending_server_fields(cx))
            .into_any_element()
    }

    /// The question before an address and its mails go.
    fn removal(&self, forget: bool, cx: &mut Context<Self>) -> AnyElement {
        let this = cx.entity().downgrade();
        let back = || {
            on_dialog(&this, |this, window, cx| {
                this.removing = None;
                this.focus.focus(window, cx);
                cx.notify();
            })
        };
        let remove = on_dialog(&this, move |_, _, cx| {
            cx.emit(AccountEvent::Remove { forget });
        });
        let toggle = cx.listener(move |this: &mut Self, _, _, cx| {
            this.removing = Some(!forget);
            cx.notify();
        });
        let label = strings::FORGET_ADDRESS.get();
        let forget = CheckRow::new("remove-learned", label, forget, toggle);
        let remove = button(
            "remove-confirm",
            strings::REMOVE,
            ButtonKind::Danger,
            remove,
        );
        let keep = button(
            "remove-cancel",
            strings::CANCEL,
            ButtonKind::Secondary,
            back(),
        );
        let name = self.editing.as_ref().map(|(a, _)| a.settings.name.clone());
        Dialog::new(strings::REMOVE_TITLE, &self.focus, back())
            .child(said(name.unwrap_or_default()))
            .child(said(strings::REMOVE_DETAIL))
            .child(forget)
            .buttons([remove, keep])
            .into_any_element()
    }
}
