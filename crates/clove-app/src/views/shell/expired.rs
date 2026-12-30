//! The notice for an address whose login expired, on every page, with the way back in.

use clove_core::mail::{Account, AccountId};
use gpui_kit::{AnyElement, Context, Window};

use super::Shell;
use crate::{
    components::{ActionButton, ButtonKind, banner},
    strings,
    views::account::AccountDialog,
};

impl Shell {
    /// One notice for each address that has to log in again.
    pub(super) fn expired_notices(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let expired: Vec<&Account> = self.book.expired().collect();
        let offered = self.book.servers().offers_microsoft();
        expired
            .into_iter()
            .map(|account| notice(account, offered, cx))
            .collect()
    }

    /// Opens the settings of the address and sends the user straight to the browser.
    fn sign_in_again(&mut self, id: AccountId, window: &mut Window, cx: &mut Context<Self>) {
        self.open_address(Some(id), window, cx);
        if let Some((dialog, _)) = &self.dialog {
            dialog.update(cx, AccountDialog::start_login);
        }
    }
}

/// `offered` is false in a build that cannot log in at Microsoft, which gets no button.
fn notice(account: &Account, offered: bool, cx: &mut Context<Shell>) -> AnyElement {
    let id = account.id;
    let number = u64::try_from(id.0).unwrap_or_default();
    let name = &account.settings.name;
    let said = format!("{name}: {} {}", strings::LOGIN_EXPIRED, strings::MAILS_STAY);
    let again = offered.then(|| {
        let open = cx.listener(move |this: &mut Shell, _, window, cx| {
            this.sign_in_again(id, window, cx);
        });
        let button = ActionButton::new(
            ("sign-in-again", number),
            strings::SIGN_IN_AGAIN,
            ButtonKind::Secondary,
        );
        gpui_kit::IntoElement::into_any_element(button.small().on_click(open))
    });
    banner(("login-expired", number), "warn", said, again, cx)
}
