//! The time as views count it, so that a test can move it.

use std::time::Instant;

use gpui_kit::App;

/// The time of day in seconds since 1970, read once and counted on by the executor.
#[derive(Debug, Clone, Copy)]
pub struct Clock {
    seconds: i64,
    started: Instant,
}

impl Clock {
    /// Reads the time of day once.
    #[must_use]
    pub fn start(cx: &App) -> Self {
        Self {
            seconds: jiff::Timestamp::now().as_second(),
            started: cx.background_executor().now(),
        }
    }

    /// The seconds since 1970 as the views see them.
    #[must_use]
    pub fn now(self, cx: &App) -> i64 {
        let passed = cx.background_executor().now() - self.started;
        self.seconds + i64::try_from(passed.as_secs()).unwrap_or_default()
    }
}
