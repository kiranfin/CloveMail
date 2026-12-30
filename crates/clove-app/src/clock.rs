//! The time as views count it, so that a test can move it.

use std::time::Instant;

use gpui_kit::App;

/// The time of day in seconds since 1970, read once and counted on by the executor.
#[derive(Clone, Copy)]
pub(crate) struct Clock {
    seconds: i64,
    started: Instant,
}

impl Clock {
    pub(crate) fn start(cx: &App) -> Self {
        Self {
            seconds: jiff::Timestamp::now().as_second(),
            started: cx.background_executor().now(),
        }
    }

    pub(crate) fn now(self, cx: &App) -> i64 {
        let passed = cx.background_executor().now() - self.started;
        self.seconds + i64::try_from(passed.as_secs()).unwrap_or_default()
    }
}
