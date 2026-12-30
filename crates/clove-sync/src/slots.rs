//! How many connections an account may have open at once.

use std::{cell::RefCell, collections::HashMap, sync::Arc};

use clove_core::mail::AccountId;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::ConnectError;

/// Providers limit the connections of one account, so no more than these are open at once.
const CONNECTIONS: usize = 3;

/// The free places for connections of each account.
#[derive(Default)]
pub(crate) struct Slots(RefCell<HashMap<AccountId, Arc<Semaphore>>>);

impl Slots {
    /// Waits for a place among the connections of an account.
    pub(crate) async fn take(
        &self,
        account: AccountId,
    ) -> Result<OwnedSemaphorePermit, ConnectError> {
        let places = || Arc::new(Semaphore::new(CONNECTIONS));
        let free = Arc::clone(self.0.borrow_mut().entry(account).or_insert_with(places));
        // It is never closed.
        free.acquire_owned().await.map_err(|_| ConnectError::Lost)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tokio::time;

    use super::*;

    #[tokio::test]
    async fn an_account_has_no_more_than_three_connections_at_once() {
        let slots = Slots::default();
        let (first, other) = (AccountId(1), AccountId(2));
        let soon = Duration::from_millis(20);
        let mut held = Vec::new();
        for _ in 0..CONNECTIONS {
            held.push(slots.take(first).await.unwrap());
        }

        assert!(time::timeout(soon, slots.take(first)).await.is_err());
        assert!(slots.take(other).await.is_ok());

        held.pop();
        assert!(time::timeout(soon, slots.take(first)).await.is_ok());
    }
}
