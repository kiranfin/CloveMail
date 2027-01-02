//! Trial only: lets the platform say when a touch happened and which frame is being drawn.

use std::cell::Cell;

use scheduler::Instant;

thread_local! {
    static TOUCH: Cell<Option<Instant>> = const { Cell::new(None) };
    static FRAME: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// The time of the touch sample that is dispatched next, if the platform knows it.
pub fn set_touch_time(time: Option<Instant>) {
    TOUCH.set(time);
}

/// The time of the frame that is drawn next, if the platform knows it.
pub fn set_frame_time(time: Option<Instant>) {
    FRAME.set(time);
}

pub(crate) fn touch_now() -> Instant {
    TOUCH.get().unwrap_or_else(Instant::now)
}

pub(crate) fn frame_now() -> Instant {
    FRAME.get().unwrap_or_else(Instant::now)
}
