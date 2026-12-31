//! How long to wait after a failure, and whether to say anything about it yet.

use std::time::Duration;

use crate::{ConnectError, SyncError, worker::Pace};

/// How often the wait after a failure doubles.
const DOUBLINGS: u32 = 4;

/// Quiet tries after the PC woke up or changed its network, which is often a few seconds
/// behind. With the waits between them they take about twenty seconds.
const SETTLING: u32 = 3;

/// What the failures of one account have been so far.
#[derive(Debug, Default)]
pub(crate) struct Patience {
    /// Failures that were said.
    failures: u32,
    /// Tries left that fail without a word, and how many of them there were.
    quiet: u32,
    quieted: u32,
}

/// Whether trying again soon can be all it takes.
fn passing(error: SyncError) -> bool {
    matches!(
        error,
        SyncError::Connect(
            ConnectError::Unreachable(_) | ConnectError::Timeout | ConnectError::Lost
        )
    )
}

impl Patience {
    /// A look went well. A server may close a line at any time, so the next loss is met
    /// with one try before anything is said.
    pub(crate) fn worked(&mut self) {
        *self = Self {
            quiet: 1,
            ..Self::default()
        };
    }

    /// The PC woke up or changed its network.
    pub(crate) fn disturbed(&mut self) {
        *self = Self {
            quiet: SETTLING,
            ..Self::default()
        };
    }

    /// How long to wait after `error`, and whether to say it.
    pub(crate) fn after(&mut self, error: SyncError, pace: &Pace) -> (bool, Duration) {
        if self.quiet > 0 && passing(error) {
            let wait = pace.settle * 2_u32.pow(self.quieted);
            self.quiet -= 1;
            self.quieted += 1;
            return (false, wait);
        }
        self.quiet = 0;
        let wait = pace.retry * 2_u32.pow(self.failures.min(DOUBLINGS));
        self.failures += 1;
        (true, wait)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PACE: Pace = Pace {
        poll: Duration::ZERO,
        idle: Duration::ZERO,
        retry: Duration::from_secs(30),
        settle: Duration::from_secs(3),
        filed: Duration::ZERO,
        sweep: Duration::ZERO,
    };

    fn lost() -> SyncError {
        ConnectError::Lost.into()
    }

    fn tries(patience: &mut Patience, count: usize) -> Vec<(bool, u64)> {
        let next = |_| patience.after(lost(), &PACE);
        let all = (0..count).map(next);
        all.map(|(said, wait)| (said, wait.as_secs())).collect()
    }

    #[test]
    fn the_pauses_grow_up_to_eight_minutes() {
        let waits = tries(&mut Patience::default(), 6);

        let said = [30, 60, 120, 240, 480, 480].map(|wait| (true, wait));
        assert_eq!(waits, said);
    }

    #[test]
    fn after_waking_up_the_first_failures_are_quiet_and_soon_tried_again() {
        let mut patience = Patience::default();
        patience.disturbed();

        let waits = tries(&mut patience, 4);

        assert_eq!(waits, [(false, 3), (false, 6), (false, 12), (true, 30)]);
    }

    #[test]
    fn a_line_lost_after_it_worked_is_tried_once_without_a_word() {
        let mut patience = Patience::default();
        patience.worked();

        assert_eq!(tries(&mut patience, 2), [(false, 3), (true, 30)]);
    }

    #[test]
    fn what_does_not_pass_is_said_at_once() {
        let mut patience = Patience::default();
        patience.disturbed();

        let (said, _) = patience.after(ConnectError::Certificate.into(), &PACE);

        assert!(said);
    }
}
