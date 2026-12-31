//! The trash of each address: whether it empties itself, how often, and emptying it now.

mod draw;

use std::{collections::HashMap, path::PathBuf};

use clove_core::mail::{Account, AccountId, EmptyEvery, EveryUnit};
use clove_store::{Emptying, MailStore};
use gpui_kit::{Context, Entity, EventEmitter, Subscription, Window};
use jiff::Timestamp;

use crate::{
    components::{FieldEvent, FieldState, field_state},
    strings,
};

/// The user wants the trash of an address emptied now.
pub(super) struct EmptyNow(pub(super) AccountId);

impl EventEmitter<EmptyNow> for TrashSettings {}

/// What the database says about one address.
#[derive(Clone, Copy)]
struct Known {
    set: Emptying,
    has_trash: bool,
}

/// The field of the number of one address.
struct Number {
    field: Entity<FieldState>,
    /// What is typed is outside the limits and not saved.
    wrong: bool,
    _typed: Subscription,
}

pub(super) struct TrashSettings {
    database: PathBuf,
    accounts: Vec<Account>,
    /// `None` if it cannot be read.
    known: Option<HashMap<AccountId, Known>>,
    numbers: HashMap<AccountId, Number>,
    /// The last change could not be saved.
    failed: bool,
}

fn read(
    database: &std::path::Path,
    accounts: &[Account],
) -> clove_store::Result<HashMap<AccountId, Known>> {
    let store = MailStore::open(database)?;
    let known = accounts.iter().map(|account| {
        let known = Known {
            set: store.emptying(account.id)?,
            has_trash: store.trash(account.id)?.is_some(),
        };
        Ok((account.id, known))
    });
    known.collect()
}

fn now() -> i64 {
    Timestamp::now().as_second()
}

impl TrashSettings {
    /// Reads nothing yet: the database is only asked once the section is shown.
    pub(super) fn new(database: PathBuf, accounts: Vec<Account>) -> Self {
        Self {
            database,
            accounts,
            known: None,
            numbers: HashMap::new(),
            failed: false,
        }
    }

    /// Takes over the addresses and reads anew.
    pub(super) fn follow(&mut self, accounts: Vec<Account>, cx: &mut Context<Self>) {
        self.accounts = accounts;
        self.look();
        cx.notify();
    }

    /// Reads anew as the section is shown, with fields that hold what is saved.
    pub(super) fn show(&mut self, cx: &mut Context<Self>) {
        self.numbers.clear();
        self.failed = false;
        self.look();
        cx.notify();
    }

    fn look(&mut self) {
        let known = read(&self.database, &self.accounts);
        self.known = known
            .inspect_err(|error| tracing::warn!(%error, "the trash settings cannot be read"))
            .ok();
    }

    fn set_of(&self, account: AccountId) -> Option<Emptying> {
        let known = self.known.as_ref()?.get(&account)?;
        Some(known.set)
    }

    fn save(
        &mut self,
        account: AccountId,
        every: EmptyEvery,
        enabled: bool,
        cx: &mut Context<Self>,
    ) {
        let saved = MailStore::open(&self.database)
            .and_then(|mut store| store.set_emptying(account, every, enabled, now()));
        if let Err(error) = &saved {
            tracing::warn!(%error, "the emptying of a trash was not saved");
        }
        self.failed = saved.is_err();
        self.look();
        cx.notify();
    }

    fn toggle(&mut self, account: AccountId, cx: &mut Context<Self>) {
        if let Some(set) = self.set_of(account) {
            self.save(account, set.every, !set.enabled, cx);
        }
    }

    /// Saves a typed number that is within the limits; another one is only pointed out.
    fn typed(&mut self, account: AccountId, cx: &mut Context<Self>) {
        let (Some(set), Some(number)) = (self.set_of(account), self.numbers.get_mut(&account))
        else {
            return;
        };
        let text = number.field.read(cx).value();
        let count = text.trim().parse().ok();
        let every = count.and_then(|count| EmptyEvery::new(count, set.every.unit()));
        number.wrong = every.is_none();
        match every {
            Some(every) if every != set.every => self.save(account, every, set.enabled, cx),
            _ => cx.notify(),
        }
    }

    fn pick_unit(
        &mut self,
        account: AccountId,
        unit: EveryUnit,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(set) = self.set_of(account).filter(|set| set.every.unit() != unit) else {
            return;
        };
        let every = set.every.in_unit(unit);
        self.save(account, every, set.enabled, cx);
        if let Some(number) = self.numbers.get_mut(&account) {
            number.wrong = false;
            let count = every.count().to_string();
            number
                .field
                .update(cx, |field, cx| field.set_value(count, window, cx));
        }
    }

    /// Makes the field of an address once it is first drawn.
    fn number(
        &mut self,
        account: AccountId,
        count: u16,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<FieldState>, bool) {
        let number = self.numbers.entry(account).or_insert_with(|| {
            let field = field_state(strings::INTERVAL, false, window, cx);
            field.update(cx, |field, cx| {
                field.set_value(count.to_string(), window, cx);
            });
            let typed = cx.subscribe(&field, move |this: &mut Self, _, event, cx| {
                if matches!(event, FieldEvent::Change) {
                    this.typed(account, cx);
                }
            });
            Number {
                field,
                wrong: false,
                _typed: typed,
            }
        });
        (number.field.clone(), number.wrong)
    }
}
