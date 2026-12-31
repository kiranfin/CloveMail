//! Which of the own addresses a mail is written from.

use crate::mail::{Account, AccountId, Mailbox, SendSettings};

/// One address the user can send from: an account's own or one of its aliases.
#[derive(Clone, PartialEq, Eq)]
pub struct Identity {
    /// The account that sends it.
    pub account: AccountId,
    /// The address in the sender line.
    pub address: String,
}

/// Every address of the accounts, each account's own before its aliases.
#[must_use]
pub fn identities<'a>(
    accounts: impl IntoIterator<Item = (&'a Account, &'a SendSettings)>,
) -> Vec<Identity> {
    let mut all = Vec::new();
    for (account, send) in accounts {
        let addresses = [&account.settings.address].into_iter().chain(&send.aliases);
        all.extend(addresses.map(|address| Identity {
            account: account.id,
            address: address.as_str().to_owned(),
        }));
    }
    all
}

/// An answer goes out from the address the mail came to, so that nobody learns of another
/// one. `received_by` is the account the mail is in, for when it names none of them, as with
/// a blind copy or a mailing list.
#[must_use]
pub fn reply_sender<'a>(
    identities: &'a [Identity],
    received_by: AccountId,
    named: &[Mailbox],
) -> Option<&'a Identity> {
    let is_named = |identity: &&Identity| {
        named
            .iter()
            .any(|to| to.address().eq_ignore_ascii_case(&identity.address))
    };
    let own = |identity: &&Identity| identity.account == received_by;
    identities
        .iter()
        .filter(own)
        .find(is_named)
        .or_else(|| identities.iter().find(is_named))
        .or_else(|| identities.iter().find(own))
}

/// A new mail uses the address chosen in the side panel, else the one used last, else the
/// first one.
#[must_use]
pub fn new_mail_sender(
    identities: &[Identity],
    chosen: Option<AccountId>,
    last_used: Option<AccountId>,
) -> Option<&Identity> {
    let of = |account: Option<AccountId>| {
        identities
            .iter()
            .find(|identity| Some(identity.account) == account)
    };
    of(chosen)
        .or_else(|| of(last_used))
        .or_else(|| identities.first())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identities() -> Vec<Identity> {
        [
            (1, "me@example.org"),
            (2, "work@example.org"),
            (2, "info@example.org"),
        ]
        .map(|(account, address)| Identity {
            account: AccountId(account),
            address: address.to_owned(),
        })
        .to_vec()
    }

    fn answer(account: i64, to: &str) -> String {
        let named = [Mailbox::new("", to)];
        let identities = identities();
        let found = reply_sender(&identities, AccountId(account), &named).unwrap();
        found.address.clone()
    }

    #[test]
    fn a_reply_comes_from_the_address_the_mail_came_to() {
        assert_eq!(answer(2, "Info@example.org"), "info@example.org");
        assert_eq!(answer(1, "work@example.org"), "work@example.org");
        assert_eq!(answer(2, "list@example.org"), "work@example.org");
    }

    #[test]
    fn a_new_mail_follows_the_side_panel_then_the_last_one() {
        let identities = identities();
        let sender = |chosen: Option<i64>, last: Option<i64>| {
            let found = new_mail_sender(&identities, chosen.map(AccountId), last.map(AccountId));
            found.unwrap().account.0
        };

        assert_eq!(sender(Some(2), Some(1)), 2);
        assert_eq!(sender(None, Some(2)), 2);
        assert_eq!(sender(None, Some(9)), 1);
        assert!(new_mail_sender(&[], None, None).is_none());
    }
}
