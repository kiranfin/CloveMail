//! How things move: three durations and one curve, so that the app moves alike everywhere.
//! "Reduce motion" finishes all of it at once, and nothing waits for it to end.

use std::time::Duration;

use gpui_kit::{
    AnyElement, App, Bounds, ContentMask, Div, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, ParentElement as _, Pixels, RenderOnce, Styled as _,
    Window,
    base::motion::{Presence, Transition},
    div, px,
};

/// Small things: a knob, a menu, something that leaves.
pub const QUICK: Duration = Duration::from_millis(150);
/// Most things.
pub const NORMAL: Duration = Duration::from_millis(240);
/// Large things that come into view.
pub const SLOW: Duration = Duration::from_millis(340);
/// How long a reading may take before it is said, so that a quick one does not flicker.
const PATIENCE: Duration = Duration::from_millis(150);

/// Between one part of a cascade and the next.
const STEP: Duration = Duration::from_millis(40);
/// Parts after this one come with it, so that a long list is not waited for.
const LAST: u32 = 12;
/// How far a part of a cascade rises.
const RISE: f32 = 18.;

/// The one curve, which starts fast and settles.
#[must_use]
pub fn curve(duration: Duration) -> Transition {
    Transition::new(duration)
}

/// How far what is called `id` has come into view, from 0 on its first frame to 1. It starts
/// anew once it was off screen.
pub fn arrived(
    id: impl Into<ElementId>,
    duration: Duration,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let presence = Presence::new(id.into(), true).transition(curve(duration));
    presence.sample(window, cx).progress
}

/// Parts of a view that come in one after the other, from the top.
#[derive(Clone, Copy)]
pub struct Cascade(Duration);

impl Cascade {
    /// Starts over when `what` is another than on the last frame, and when `id` was off
    /// screen.
    pub fn of(id: impl Into<ElementId>, what: u64, window: &mut Window, cx: &mut App) -> Self {
        let now = cx.background_executor().now();
        let state = window.use_keyed_state(id.into(), cx, |_, _| (what, now));
        let (shown, start) = *state.read(cx);
        let start = if shown == what {
            start
        } else {
            state.update(cx, |state, _| *state = (what, now));
            now
        };
        let elapsed = if cx.reduce_motion() {
            Duration::MAX
        } else {
            now.saturating_duration_since(start)
        };
        if elapsed < STEP * LAST + SLOW {
            window.request_animation_frame();
        }
        Self(elapsed)
    }

    /// Part `at`, faded in and risen as far as it has come. Its height stays the same.
    pub fn part(self, at: usize, content: impl IntoElement) -> Div {
        let wait = STEP * u32::try_from(at).map_or(LAST, |at| at.min(LAST));
        let left = 1. - self.0.saturating_sub(wait).div_duration_f32(SLOW).min(1.);
        // The same shape of curve as everywhere: fast first, then settling.
        let progress = 1. - left * left * left;
        let frame = div().w_full().flex_shrink_0().child(content);
        if progress >= 1. {
            return frame;
        }
        frame
            .opacity(progress)
            .relative()
            .top(px(RISE * (1. - progress)))
    }
}

/// `full` pixels of height at most while something unfolds or folds, none once it is open.
/// What is higher than `full` shows the rest at once when done.
pub fn folded(content: impl IntoElement, progress: f32, full: f32) -> Div {
    let frame = div().w_full().flex_shrink_0().child(content);
    if progress >= 1. {
        return frame;
    }
    frame
        .max_h(px(full * progress))
        .overflow_hidden()
        .opacity(progress)
}

/// Fades its frame in, and lets it rise or drop into place.
#[derive(IntoElement)]
pub struct Appear {
    id: ElementId,
    frame: Div,
    duration: Duration,
    from: f32,
}

impl Appear {
    /// `frame` holds the content and says how it is laid out.
    pub fn new(id: impl Into<ElementId>, frame: Div) -> Self {
        Self {
            id: id.into(),
            frame,
            duration: NORMAL,
            from: 0.,
        }
    }

    /// Comes from this many pixels below its place, or above it if negative.
    #[must_use]
    pub fn rising(mut self, from: f32) -> Self {
        self.from = from;
        self
    }

    /// For what has to be there fast.
    #[must_use]
    pub fn quick(mut self) -> Self {
        self.duration = QUICK;
        self
    }
}

impl RenderOnce for Appear {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let progress = arrived(self.id, self.duration, window, cx);
        let frame = self.frame.opacity(progress);
        if progress < 1. && self.from != 0. {
            frame.relative().top(px(self.from * (1. - progress)))
        } else {
            frame
        }
    }
}

/// Shows its content only after a moment, for words about a reading that is mostly quick.
#[derive(IntoElement)]
pub struct Late {
    id: ElementId,
    content: AnyElement,
}

impl Late {
    /// `id` names the reading, so that each one gets its own moment.
    pub fn new(id: impl Into<ElementId>, content: AnyElement) -> Self {
        Self {
            id: id.into(),
            content,
        }
    }
}

impl RenderOnce for Late {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let due = window.use_keyed_state(self.id, cx, |_, cx| {
            cx.spawn(async move |due, cx| {
                cx.background_executor().timer(PATIENCE).await;
                // The reading is done if nothing waits for this anymore.
                let _ = due.update(cx, |due, cx| {
                    *due = true;
                    cx.notify();
                });
            })
            .detach();
            false
        });
        let shown = if *due.read(cx) { 1. } else { 0. };
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .opacity(shown)
            .child(self.content)
    }
}

/// Draws its content so that no click or wheel reaches it, for what is on its way out.
pub struct Inert(AnyElement);

impl Inert {
    /// Wraps what is drawn once more but not used.
    pub fn new(content: impl IntoElement) -> Self {
        Self(content.into_any_element())
    }
}

impl Element for Inert {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.0.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        // Where the pointer can reach is noted here, so nothing of it can be reached.
        let nowhere = ContentMask {
            bounds: Bounds::default(),
        };
        window.with_content_mask(Some(nowhere), |window| self.0.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.0.paint(window, cx);
    }
}
