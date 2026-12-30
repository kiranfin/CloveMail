//! The states of a mail on its way out. A mail may be sent late, but never twice and never
//! lost, so every step is one of the arrows here and anything else is refused.

/// Minutes to wait before the next try, after each try that did not reach the server.
const RETRY_MINUTES: [i64; 3] = [1, 5, 15];

/// Why a mail did not go out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// The server said no to the mail.
    Refused,
    /// The server takes none of the recipients.
    Recipients,
    /// Wrong or missing password.
    Login,
    /// More than the server takes.
    TooLarge,
    /// An address with umlauts before the `@`, which the server cannot carry.
    Address,
    /// No secured line with a server that proves who it is.
    Insecure,
    /// No usable server for sending is known.
    Settings,
    /// The server could not be reached, also not on the later tries.
    Unreachable,
    /// Sending through Microsoft Graph was not allowed yet.
    Permission,
}

/// Where a mail of the outbox stands. Times are seconds since 1970.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Goes out at `due`. Until then it can be taken back.
    Waiting {
        /// When to send it.
        due: i64,
        /// Tries made so far.
        attempts: usize,
    },
    /// Being handed to the server. Written down before the first byte goes out.
    Sending {
        /// Tries made so far, this one included.
        attempts: usize,
    },
    /// The server took it.
    Sent,
    /// Nothing went out. The user decides.
    Failed(Failure),
    /// The connection broke after the text was handed over: the server may have it.
    Unknown,
    /// Back in the composer.
    Draft,
}

/// What happens to a mail of the outbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The user takes it back or wants to change it.
    Edit,
    /// Its time has come.
    Start,
    /// The server accepted the text.
    Accepted,
    /// The try ended before the text was accepted: no connection, or "try again later".
    NotTaken,
    /// It cannot go out like this, and trying again would not help.
    Refused(Failure),
    /// The connection was lost while waiting for the answer to the text.
    NoAnswer,
    /// It was found in the sent folder.
    FoundSent,
    /// The user asks to send it again, or now.
    SendNow,
}

/// The state after `event` at time `now`, or `None` if that cannot happen there.
#[must_use]
pub fn after(state: State, event: Event, now: i64) -> Option<State> {
    let at_once = State::Waiting {
        due: now,
        attempts: 0,
    };
    let next = match (state, event) {
        (State::Waiting { .. } | State::Failed(_) | State::Unknown, Event::Edit) => State::Draft,
        (State::Waiting { due, attempts }, Event::Start) if due <= now => State::Sending {
            attempts: attempts + 1,
        },
        (State::Waiting { .. } | State::Failed(_) | State::Unknown, Event::SendNow) => at_once,
        (State::Sending { .. }, Event::Accepted) | (State::Unknown, Event::FoundSent) => {
            State::Sent
        }
        (State::Sending { attempts }, Event::NotTaken) => retry(attempts, now),
        (State::Sending { .. }, Event::Refused(why)) => State::Failed(why),
        (State::Sending { .. }, Event::NoAnswer) => State::Unknown,
        _ => return None,
    };
    Some(next)
}

fn retry(attempts: usize, now: i64) -> State {
    match RETRY_MINUTES.get(attempts.saturating_sub(1)) {
        Some(minutes) => State::Waiting {
            due: now + minutes * 60,
            attempts,
        },
        None => State::Failed(Failure::Unreachable),
    }
}

/// What a state found at the start of the program means. A waiting mail is not sent by
/// surprise, and one that was being sent may have arrived.
#[must_use]
pub const fn after_restart(state: State) -> State {
    match state {
        State::Waiting { .. } => State::Draft,
        State::Sending { .. } => State::Unknown,
        kept => kept,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WAITING: State = State::Waiting {
        due: 100,
        attempts: 0,
    };
    const SENDING: State = State::Sending { attempts: 1 };

    #[test]
    fn a_mail_waits_then_goes_and_can_be_taken_back_until_then() {
        assert_eq!(after(WAITING, Event::Start, 99), None);
        assert_eq!(after(WAITING, Event::Start, 100), Some(SENDING));
        assert_eq!(after(WAITING, Event::Edit, 0), Some(State::Draft));
        assert_eq!(after(SENDING, Event::Edit, 0), None);
        assert_eq!(after(SENDING, Event::Accepted, 0), Some(State::Sent));
    }

    #[test]
    fn a_mail_that_was_not_taken_is_tried_three_more_times() {
        let mut state = WAITING;
        let mut waits = Vec::new();
        let mut now = 100;
        loop {
            state = after(state, Event::Start, now).unwrap();
            state = after(state, Event::NotTaken, now).unwrap();
            let State::Waiting { due, .. } = state else {
                break;
            };
            waits.push((due - now) / 60);
            now = due;
        }

        assert_eq!(waits, [1, 5, 15]);
        assert_eq!(state, State::Failed(Failure::Unreachable));
    }

    #[test]
    fn a_mail_that_may_have_arrived_is_never_sent_without_a_click() {
        let unknown = after(SENDING, Event::NoAnswer, 0).unwrap();

        assert_eq!(unknown, State::Unknown);
        assert_eq!(after(unknown, Event::Start, i64::MAX), None);
        assert_eq!(after(unknown, Event::NotTaken, 0), None);
        assert_eq!(after(unknown, Event::FoundSent, 0), Some(State::Sent));
    }

    #[test]
    fn a_refusal_keeps_its_reason_until_the_user_decides() {
        let failed = after(SENDING, Event::Refused(Failure::Login), 0).unwrap();

        assert_eq!(failed, State::Failed(Failure::Login));
        assert_eq!(after(failed, Event::Start, i64::MAX), None);
        assert_eq!(after(failed, Event::SendNow, 100), Some(WAITING));
    }

    #[test]
    fn a_sent_mail_never_moves_again() {
        for event in [
            Event::Edit,
            Event::Start,
            Event::NotTaken,
            Event::NoAnswer,
            Event::SendNow,
        ] {
            assert_eq!(after(State::Sent, event, i64::MAX), None, "{event:?}");
        }
    }

    #[test]
    fn after_a_crash_nothing_goes_out_by_itself() {
        assert_eq!(after_restart(WAITING), State::Draft);
        assert_eq!(after_restart(SENDING), State::Unknown);
        assert_eq!(after_restart(State::Sent), State::Sent);
    }
}
