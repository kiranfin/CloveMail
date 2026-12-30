//! Sends the mails of the outbox when their time has come. There is one such task for all
//! accounts, so that no mail is ever taken twice, and it is never cut off while it sends.

use std::{rc::Rc, time::Duration};

use clove_core::{
    compose::{DraftId, Event, Failure},
    mail::{Account, SendWay, SignIn, sending_server},
};
use clove_store::{MailStore, StoreError, WaitingMail};
use secrecy::SecretString;

use super::{
    deliver::{Delivery, Parcel, deliver, not_connected},
    graph,
    message::{envelope, with_blind_copies},
    senders::Senders,
};
use crate::{ConnectError, Connector, Proof, Surroundings, SyncError, TokenError, TokenKeeper};

/// The longest to sleep, so that a clock that jumps does not hold a mail back.
const NAP: Duration = Duration::from_mins(1);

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
        senders.outbox_news(wait.map(|wait| wait.min(NAP))).await;
    }
}

/// Sends every mail that is due. Returns how long until the next one, if one waits.
async fn send_due(around: &Surroundings, senders: &Senders) -> Result<Option<Duration>, SyncError> {
    loop {
        let waiting = MailStore::open(around.database())?.waiting_mails()?;
        let mut known = waiting
            .into_iter()
            .filter_map(|mail| Some((mail, senders.of(mail.account)?)));
        let Some((WaitingMail { draft, due, .. }, (account, proof))) = known.next() else {
            return Ok(None);
        };
        let ahead = due.saturating_sub(now());
        if ahead > 0 {
            let ahead = u64::try_from(ahead).unwrap_or_default();
            return Ok(Some(Duration::from_secs(ahead)));
        }
        send(around, draft, &account, &proof).await?;
        // Whatever became of it, the sent folder may have to be looked at.
        senders.file();
    }
}

/// One try for one mail. That it is being sent is written down before anything goes out.
async fn send(
    around: &Surroundings,
    id: DraftId,
    account: &Account,
    proof: &Proof,
) -> Result<(), SyncError> {
    let mut store = MailStore::open(around.database())?;
    if store.move_mail(id, Event::Start, now())?.is_none() {
        return Ok(());
    }
    let delivery = attempt(around, &mut store, id, account, proof).await?;
    store.note_refused(id, &delivery.refused)?;
    if let Some(limit) = delivery.limit {
        store.set_size_limit(account.id, (limit > 0).then_some(limit))?;
    }
    store.move_mail(id, delivery.event, now())?;
    Ok(())
}

async fn attempt(
    around: &Surroundings,
    store: &mut MailStore,
    id: DraftId,
    account: &Account,
    proof: &Proof,
) -> Result<Delivery, StoreError> {
    let (Some(draft), Some(mail)) = (store.draft(id)?, store.outbox_mail(id)?) else {
        return Ok(Event::NotTaken.into());
    };
    let Ok(connector) = around.connector() else {
        return Ok(Event::Refused(Failure::Insecure).into());
    };
    let keeper = match proof {
        Proof::Login(keeper) if account.settings.sign_in == SignIn::Microsoft => Some(keeper),
        _ => None,
    };
    // Graph reads the recipients from the mail, so the blind ones have to stand in it.
    let Ok(whole) = with_blind_copies(&draft, &mail.bytes) else {
        return Ok(Event::Refused(Failure::Address).into());
    };
    if let Some(keeper) = keeper
        && store.send_way(account.id)? == SendWay::Graph
    {
        return Ok(through_graph(&connector, keeper, whole).await);
    }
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
    // Asked first, so that a no below is one of the server and not of the renewal.
    if let Err(error) = proof.secret().await {
        return Ok(not_connected(error).into());
    }
    match deliver(&connector, &account.settings, &server, proof, &parcel).await {
        Err(ConnectError::Rejected) if keeper.is_some() => {}
        Err(error) => return Ok(not_connected(error).into()),
        Ok(delivery) => return Ok(delivery),
    }
    let Some(keeper) = keeper else {
        return Ok(Event::Refused(Failure::Login).into());
    };
    // The server refused the login, so nothing went out and nothing can go out twice.
    store.set_send_way(account.id, SendWay::Graph)?;
    Ok(through_graph(&connector, keeper, whole).await)
}

async fn through_graph(connector: &Connector, keeper: &TokenKeeper, mail: Vec<u8>) -> Delivery {
    let token: SecretString = match keeper.graph_access().await {
        Ok(token) => token,
        Err(TokenError::Offline) => return Event::NotTaken.into(),
        Err(TokenError::NotAllowed) => return Event::Refused(Failure::Permission).into(),
        Err(TokenError::Expired | TokenError::Refused | TokenError::Vault) => {
            return Event::Refused(Failure::Login).into();
        }
    };
    let patience = connector.patience();
    graph::deliver(keeper.graph_api(), token, mail, patience).await
}

#[cfg(test)]
mod tests;
