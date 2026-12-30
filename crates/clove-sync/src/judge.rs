//! Judges the mails that wait for it in the background: new ones, changed ones, and all of
//! them after the rules of importance changed.

use std::{rc::Rc, time::Duration};

use clove_store::{MailStore, StoreError};
use jiff::tz::TimeZone;
use tokio::time;

use crate::worker::Surroundings;

/// How long the database is held for one batch.
const BATCH: Duration = Duration::from_millis(20);
/// Between two batches, so that whoever else wants to write gets in.
const PAUSE: Duration = Duration::from_millis(20);
/// Between two looks while nothing waits.
const REST: Duration = Duration::from_secs(2);
/// After a failure.
const RETRY: Duration = Duration::from_mins(1);

/// Runs as long as the sync thread does.
pub(crate) async fn keep_judging(surroundings: Rc<Surroundings>) {
    loop {
        let failed = judge_on(&surroundings).await;
        tracing::warn!(error = %failed, "mails were not judged");
        time::sleep(RETRY).await;
    }
}

/// Judges on one connection until it fails.
async fn judge_on(surroundings: &Surroundings) -> StoreError {
    let zone = TimeZone::system();
    let mut store = match MailStore::open(surroundings.database()) {
        Ok(store) => store,
        Err(error) => return error,
    };
    loop {
        match store.judge_waiting(&zone, BATCH) {
            Ok(0) => time::sleep(REST).await,
            Ok(_) => time::sleep(PAUSE).await,
            Err(error) => return error,
        }
    }
}

#[cfg(test)]
mod tests {
    use clove_core::mail::{Envelope, Flags, FolderRole, Tls};
    use clove_store::NewMessage;

    use super::*;
    use crate::{
        Syncer, events,
        testing::{Scratch, account},
    };

    #[tokio::test]
    async fn mails_that_were_there_before_are_judged_without_being_asked() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let id = store.add_account(&account(993, Tls::Direct)).unwrap();
        let inbox = store.folder(id, FolderRole::Inbox, "INBOX").unwrap().id;
        let mail = NewMessage {
            uid: 1,
            envelope: Envelope::default(),
            flags: Flags::default(),
            preview: String::new(),
        };
        store.save_messages(inbox, &[mail]).unwrap();
        assert_eq!(store.unjudged(1).unwrap().len(), 1);

        let (events, _news) = events();
        let _syncer = Syncer::start(scratch.database(), events);

        let judged = async {
            while !store.unjudged(1).unwrap().is_empty() {
                time::sleep(PAUSE).await;
            }
        };
        let in_time = time::timeout(Duration::from_secs(10), judged).await;
        assert!(in_time.is_ok());
    }
}
