//! The pages of adding an address.

use clove_core::mail::Tls;
use clove_flow::trouble::Field;
use clove_ui::{
    components::{
        phone::{asked_field, round_button, sp, wide_button},
        provider_mark,
    },
    strings, theme,
};
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _, div, px,
};

use super::{
    Phone,
    parts::{boxed, label, quiet},
    typed,
};
use crate::{
    app::frame::Room,
    nav::{Sheet, Step},
};

/// The fields a page shows, so that what is wrong elsewhere stands above its button.
fn fields_of(step: Step) -> &'static [Field] {
    match step {
        Step::Address => &[Field::Address],
        Step::Password => &[Field::Password],
        Step::Server => &[
            Field::Host,
            Field::Port,
            Field::User,
            Field::SmtpHost,
            Field::SmtpPort,
        ],
        Step::Name => &[],
    }
}

impl Phone {
    fn wrong(&self, field: Field) -> Option<SharedString> {
        let (at, words) = self.setup.trouble?;
        (at == Some(field)).then(|| words.get().into())
    }

    fn question(
        &self,
        id: &'static str,
        words: strings::Text,
        field: Field,
        end: Option<AnyElement>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let fields = &self.setup.fields;
        let state = match field {
            Field::Address => &fields.address,
            Field::Password => &fields.password,
            Field::Host => &fields.host,
            Field::Port => &fields.port,
            Field::User => &fields.user,
            Field::SmtpHost => &fields.smtp_host,
            Field::Alias | Field::SmtpPort => &fields.smtp_port,
        };
        asked_field(id, words.get(), state, end, self.wrong(field), cx)
    }

    /// Below the title: which address this is about.
    fn who(&self, cx: &mut Context<Self>) -> AnyElement {
        let saved = self.setup.editing.and_then(|id| self.account(id));
        let address = saved.map_or_else(
            || typed(&self.setup.fields.address, cx),
            |account| account.settings.address.as_str().to_owned(),
        );
        let provider = saved.map_or_else(
            || self.provider(cx),
            |account| Some(clove_core::mail::provider_of(&account.settings)),
        );
        div()
            .px(px(18.))
            .flex()
            .items_center()
            .gap(px(10.))
            .children(provider.map(|provider| provider_mark(Some(provider), cx)))
            .child(div().flex_1().min_w_0().truncate().child(address))
            .into_any_element()
    }

    fn address_page(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut body =
            vec![self.question("ask-address", strings::ADDRESS, Field::Address, None, cx)];
        if let Some(provider) = self.provider(cx) {
            let change = wide_button(
                "change-provider",
                None,
                strings::PHONE_CHANGE,
                false,
                Self::go(cx, |nav| nav.sheet = Some(Sheet::Providers)),
                cx,
            );
            let selection = theme::current(cx).colors.selection;
            let name = strings::provider_name(provider);
            let found = div()
                .mx(px(14.))
                .pl(px(16.))
                .pr(px(6.))
                .py(px(6.))
                .flex()
                .items_center()
                .gap(px(14.))
                .rounded(px(18.))
                .bg(selection)
                .child(provider_mark(Some(provider), cx))
                .child(
                    div()
                        .flex_1()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!("{} {name}", strings::RECOGNIZED)),
                )
                .child(change);
            body.push(found.into_any_element());
        }
        body
    }

    fn eye(cx: &mut Context<Self>) -> AnyElement {
        let toggle = Self::tap(cx, |this, window, cx| {
            this.setup.shown_password = !this.setup.shown_password;
            let masked = !this.setup.shown_password;
            let field = this.setup.fields.password.clone();
            field.update(cx, |field, cx| field.set_masked(masked, window, cx));
            cx.notify();
        });
        let label = strings::PHONE_SHOW_PASSWORD;
        round_button("show-password", "eye", label, 44., false, toggle, cx)
    }

    fn password_page(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut body = vec![self.who(cx)];
        let provider = self.provider(cx).or_else(|| {
            let account = self.setup.editing.and_then(|id| self.account(id))?;
            Some(clove_core::mail::provider_of(&account.settings))
        });
        if let Some((head, words)) = provider.and_then(strings::provider_help) {
            let head = Some(head.get().into());
            body.push(boxed(head, words.get().into(), false, cx));
        }
        let eye = Some(Self::eye(cx));
        body.push(self.question("ask-password", strings::PASSWORD, Field::Password, eye, cx));
        body.push(quiet(strings::PHONE_PASSWORD_SAFE.get(), cx));
        body
    }

    /// TLS or STARTTLS, `sending` for the server that mails go to.
    fn securing(&self, sending: bool, cx: &mut Context<Self>) -> AnyElement {
        let current = if sending {
            self.setup.smtp_tls
        } else {
            self.setup.tls
        };
        let ids = if sending {
            ["smtp-tls", "smtp-starttls"]
        } else {
            ["imap-tls", "imap-starttls"]
        };
        let choices = [(Tls::Direct, "TLS"), (Tls::StartTls, "STARTTLS")];
        let buttons = choices.into_iter().zip(ids).map(|((tls, name), id)| {
            let choose = Self::tap(cx, move |this, _, cx| {
                if sending {
                    this.setup.smtp_tls = tls;
                } else {
                    this.setup.tls = tls;
                }
                this.setup.drop_check();
                cx.notify();
            });
            wide_button(id, None, name, current == tls, choose, cx)
        });
        div()
            .px(px(14.))
            .flex()
            .gap(px(8.))
            .children(buttons)
            .into_any_element()
    }

    fn server_page(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let imap = [
            ("ask-host", strings::HOST, Field::Host),
            ("ask-port", strings::PORT, Field::Port),
        ];
        let smtp = [
            ("ask-smtp-host", strings::SMTP_HOST, Field::SmtpHost),
            ("ask-smtp-port", strings::SMTP_PORT, Field::SmtpPort),
        ];
        let mut body = vec![self.who(cx), label(strings::PHONE_RECEIVING.get(), cx)];
        body.extend(imap.map(|(id, words, field)| self.question(id, words, field, None, cx)));
        body.push(self.securing(false, cx));
        body.push(label(strings::PHONE_SENDING.get(), cx));
        body.extend(smtp.map(|(id, words, field)| self.question(id, words, field, None, cx)));
        body.push(self.securing(true, cx));
        body.push(self.question("ask-user", strings::USER, Field::User, None, cx));
        body
    }

    fn main_button(&self, step: Step, cx: &mut Context<Self>) -> AnyElement {
        let unknown = self.setup.editing.is_none()
            && self.provider(cx) == Some(clove_core::mail::Provider::Other);
        let words = match step {
            _ if self.setup.running.is_some() => strings::CHECKING,
            Step::Address => strings::PHONE_NEXT_STEP,
            Step::Password if unknown => strings::PHONE_NEXT_STEP,
            Step::Password | Step::Server => strings::CHECK_AND_SAVE,
            Step::Name => strings::PHONE_DONE_PICKING,
        };
        let run = Self::tap(cx, Self::next_step);
        wide_button("setup-next", None, words, true, run, cx)
    }

    /// What went wrong away from the fields of the page.
    fn fault(&self, step: Step, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (field, words) = self.setup.trouble?;
        if field.is_some_and(|field| fields_of(step).contains(&field)) {
            return None;
        }
        let failed = self.setup.sending_failed;
        let head = failed.then(|| strings::SENDING_FAILED.get().into());
        Some(boxed(head, words.get().into(), true, cx))
    }

    pub(in crate::app) fn setup_page(
        &self,
        step: Step,
        room: Room,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (title, body) = match step {
            Step::Address => (strings::ADD_ADDRESS_HINT, self.address_page(cx)),
            Step::Password => (strings::PASSWORD, self.password_page(cx)),
            Step::Server => (strings::PHONE_SERVER, self.server_page(cx)),
            Step::Name => (strings::PHONE_HOW_CALLED, self.name_page(cx)),
        };
        let back = Self::tap(cx, |this, window, cx: &mut Context<Self>| {
            this.back(window, cx);
        });
        let fault = self.fault(step, cx);
        // The way back stands only where there is something to go back to.
        let leave = (step != Step::Name)
            .then(|| round_button("back", "left", strings::BACK, 44., true, back, cx));
        let heading = div()
            .px(px(18.))
            .text_size(sp(30.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(title.get());
        let scrolled = div()
            .id("setup")
            .test_support()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(14.))
            .pb(px(14.))
            .child(heading)
            .children(body)
            .children(fault);
        div()
            .size_full()
            .pt(room.top + px(4.))
            .pb(room.low + px(14.))
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(48.))
                    .px(px(14.))
                    .flex()
                    .items_center()
                    .children(leave),
            )
            .child(scrolled)
            .child(
                div()
                    .px(px(14.))
                    .pt(px(8.))
                    .flex()
                    .flex_col()
                    .child(self.main_button(step, cx)),
            )
            .into_any_element()
    }
}
