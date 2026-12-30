//! Sends the mails of the outbox when their time has come. There is one such task for all
//! accounts, so that no mail is ever taken twice, and it is never cut off while it sends.

use std::{cell::RefCell, collections::HashMap, rc::Rc, time::Duration};

use clove_core::{
    compose::{DraftId, Event, Failure},
    mail::{Account, AccountId, sending_server},
};
use clove_store::{MailStore, StoreError, WaitingMail};
use secrecy::SecretString;
use tokio::{sync::Notify, time};

use super::{
    deliver::{Delivery, Parcel, deliver},
    message::envelope,
};
use crate::{Surroundings, SyncError};

/// The longest to sleep, so that a clock that jumps does not hold a mail back.
const NAP: Duration = Duration::from_mins(1);

/// What the task knows about the accounts, and how to wake it.
#[derive(Default)]
pub(crate) struct Senders {
    accounts: RefCell<HashMap<AccountId, (Account, SecretString)>>,
    wake: Notify,
}

impl Senders {
    /// Mails of this account can be sent from now on.
    pub(crate) fn know(&self, account: Account, password: SecretString) {
        let known = (account.id, (account, password));
        self.accounts.borrow_mut().insert(known.0, known.1);
        self.wake.notify_one();
    }

    pub(crate) fn forget(&self, account: AccountId) {
        self.accounts.borrow_mut().remove(&account);
    }

    /// Something was put into the outbox.
    pub(crate) fn wake(&self) {
        self.wake.notify_one();
    }

    fn of(&self, account: AccountId) -> Option<(Account, SecretString)> {
        self.accounts.borrow().get(&account).cloned()
    }
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

/// Runs as long as the sync thread does.
pub(crate) async fn post(around: Rc<Surroundings>, senders: Rc<Senders>) {
    loop {
        let wait = match send_due(&around, &senders).await {
            Ok(wait) => wait,
            Err(error) => {
                tracing::warn!(%error, "the outbox cannot be read");
                Some(NAP)
            }
        };
        match wait {
            Some(wait) => {
                // Woken or not, the outbox is looked at again.
                let _ = time::timeout(wait.min(NAP), senders.wake.notified()).await;
            }
            None => senders.wake.notified().await,
        }
    }
}

/// Sends every mail that is due. Returns how long until the next one, if one waits.
async fn send_due(around: &Surroundings, senders: &Senders) -> Result<Option<Duration>, SyncError> {
    loop {
        let waiting = MailStore::open(around.database())?.waiting_mails()?;
        let mut known = waiting
            .into_iter()
            .filter_map(|mail| Some((mail, senders.of(mail.account)?)));
        let Some((WaitingMail { draft, due, .. }, (account, password))) = known.next() else {
            return Ok(None);
        };
        let ahead = due.saturating_sub(now());
        if ahead > 0 {
            let ahead = u64::try_from(ahead).unwrap_or_default();
            return Ok(Some(Duration::from_secs(ahead)));
        }
        send(around, draft, &account, &password).await?;
    }
}

/// One try for one mail. That it is being sent is written down before anything goes out.
async fn send(
    around: &Surroundings,
    id: DraftId,
    account: &Account,
    password: &SecretString,
) -> Result<(), SyncError> {
    let mut store = MailStore::open(around.database())?;
    if store.move_mail(id, Event::Start, now())?.is_none() {
        return Ok(());
    }
    let delivery = attempt(around, &store, id, account, password).await?;
    store.note_refused(id, &delivery.refused)?;
    store.move_mail(id, delivery.event, now())?;
    Ok(())
}

async fn attempt(
    around: &Surroundings,
    store: &MailStore,
    id: DraftId,
    account: &Account,
    password: &SecretString,
) -> Result<Delivery, StoreError> {
    let (Some(draft), Some(mail)) = (store.draft(id)?, store.outbox_mail(id)?) else {
        return Ok(Event::NotTaken.into());
    };
    let saved = store.sending_server(account.id)?;
    let Some(server) = saved.or_else(|| sending_server(&account.settings.address)) else {
        return Ok(Event::Refused(Failure::Settings).into());
    };
    let Ok((from, recipients)) = envelope(&draft) else {
        return Ok(Event::Refused(Failure::Address).into());
    };
    let parcel = Parcel {
        from,
        recipients,
        bytes: &mail.bytes,
    };
    let Ok(connector) = around.connector() else {
        return Ok(Event::Refused(Failure::Insecure).into());
    };
    Ok(deliver(&connector, &account.settings, &server, password, &parcel).await)
}

#[cfg(test)]
mod tests;
