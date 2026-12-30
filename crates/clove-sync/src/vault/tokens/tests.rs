//! Against the real Credential Manager, with made up tokens that are removed again.

use clove_core::mail::Tls;

use super::{super::one_at_a_time, *};
use crate::testing::account;

fn scratch(name: &str) -> Vault {
    Vault::named(&format!("CloveMail-test-{name}-{}", std::process::id()))
}

fn load(vault: &Vault, account: &AccountSettings) -> Option<String> {
    let token = vault.load_token(account).unwrap();
    token.map(|token| token.expose_secret().to_owned())
}

/// Removes the tokens of a test even if it fails: leftovers fill the store of Windows.
struct Cleanup<'a>(&'a Vault, &'a [AccountSettings]);

impl Drop for Cleanup<'_> {
    fn drop(&mut self) {
        for account in self.1 {
            let _ = self.0.delete_token(account);
        }
    }
}

/// Whether Windows still holds this piece.
fn stored(vault: &Vault, account: &AccountSettings, set: u8, number: u16) -> bool {
    let piece = vault.piece(account, set, number).unwrap();
    let _turn = one_at_a_time();
    !matches!(piece.get_secret(), Err(Error::NoEntry))
}

/// Longer than two pieces, and different at every place.
fn long_token() -> String {
    let numbers: Vec<String> = (0..1500).map(|n| n.to_string()).collect();
    numbers.join(".")
}

#[test]
fn a_long_token_comes_back_whole_is_replaced_and_removed() {
    let vault = scratch("long");
    let jo = account(993, Tls::Direct);
    let _cleanup = Cleanup(&vault, std::slice::from_ref(&jo));
    assert_eq!(load(&vault, &jo), None);

    vault.save_token(&jo, &long_token().into()).unwrap();
    let long = load(&vault, &jo);
    vault.save_token(&jo, &"short".into()).unwrap();
    let short = load(&vault, &jo);
    let left_over = stored(&vault, &jo, 0, 1);
    vault.delete_token(&jo).unwrap();

    assert_eq!(long, Some(long_token()));
    assert_eq!(short.as_deref(), Some("short"));
    assert!(!left_over);
    assert_eq!(load(&vault, &jo), None);
    assert_eq!(vault.delete_token(&jo), Ok(()));
}

#[test]
fn a_token_with_a_missing_or_foreign_piece_counts_as_none() {
    let vault = scratch("broken");
    let jo = account(993, Tls::Direct);
    let _cleanup = Cleanup(&vault, std::slice::from_ref(&jo));
    vault.save_token(&jo, &long_token().into()).unwrap();

    let second = vault.piece(&jo, 0, 1).unwrap();
    {
        let _turn = one_at_a_time();
        second.set_secret(&[b'x'; PIECE]).unwrap();
    }
    let foreign = load(&vault, &jo);
    {
        let _turn = one_at_a_time();
        second.delete_credential().unwrap();
    }
    let missing = load(&vault, &jo);
    vault.delete_token(&jo).unwrap();
    let third = stored(&vault, &jo, 0, 2);

    assert_eq!(foreign, None);
    assert_eq!(missing, None);
    // Removing leaves nothing behind a gap either.
    assert!(!third);
}

/// Regression: without taking turns, Windows said yes to writes and removals that happened at
/// the same time and lost them.
#[test]
fn tokens_of_several_accounts_saved_at_the_same_time_are_kept_and_removed() {
    let vault = scratch("together");
    let accounts: Vec<AccountSettings> = (0..8)
        .map(|number| {
            let mut one = account(993, Tls::Direct);
            one.user = format!("user{number}@example.org");
            one
        })
        .collect();
    let _cleanup = Cleanup(&vault, &accounts);
    let rounds = |one: &AccountSettings| {
        (0..10).all(|_| {
            let saved = vault.save_token(one, &long_token().into());
            let kept = load(&vault, one) == Some(long_token());
            saved.is_ok() && kept && vault.delete_token(one).is_ok()
        })
    };

    let kept = std::thread::scope(|scope| {
        let saving: Vec<_> = accounts
            .iter()
            .map(|one| scope.spawn(|| rounds(one)))
            .collect();
        saving.into_iter().all(|thread| thread.join().unwrap())
    });
    let left = accounts
        .iter()
        .flat_map(|one| (0..3).map(move |number| (one, number)))
        .filter(|(one, number)| stored(&vault, one, 0, *number) || stored(&vault, one, 1, *number))
        .count();

    assert!(kept);
    assert_eq!(left, 0, "removed pieces are still there");
}
