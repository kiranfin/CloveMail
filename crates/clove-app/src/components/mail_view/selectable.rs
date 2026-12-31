//! Running text that can be marked and copied and whose links can be clicked. GPUI Kit has
//! either of the two, so this puts its selection around the text with links.

use std::rc::Rc;

use super::Reveal;
use gpui_kit::{
    App, Bounds, Element, ElementId, GlobalElementId, Hitbox, HitboxBehavior, Hsla,
    InspectorElementId, InteractiveText, LayoutId, Pixels, Point, Role, SharedString, Subscription,
    TextLayout, Window, accesskit,
    base::{TextSelectionHandle, TextSelectionRegistration, TextSelectionRun},
    fill, point,
};

/// What a text keeps between frames.
struct Retained {
    handle: TextSelectionHandle,
    // A drag changes the selection without a frame of its own.
    refresh: Rc<Subscription>,
}

/// One text of a mail.
pub(super) struct Selectable {
    id: ElementId,
    /// The words, as they are copied.
    text: SharedString,
    layout: TextLayout,
    /// Its place in reading order.
    order: u64,
    color: Hsla,
    inner: InteractiveText,
    /// A place in the text to bring into view.
    reveal: Option<(usize, Reveal)>,
    /// The level of a heading, 0 for running text.
    heading: u8,
}

impl Selectable {
    pub(super) fn new(
        id: ElementId,
        (text, layout): (SharedString, TextLayout),
        inner: InteractiveText,
        order: u64,
        color: Hsla,
    ) -> Self {
        Self {
            id,
            text,
            layout,
            order,
            color,
            inner,
            reveal: None,
            heading: 0,
        }
    }

    /// Has a screen reader tell the text as a heading of `level`, 0 being none.
    pub(super) fn heading(mut self, level: u8) -> Self {
        self.heading = level;
        self
    }

    /// Has `reveal` told where the byte `at` of the text stands.
    pub(super) fn revealing(mut self, at: usize, reveal: Reveal) -> Self {
        self.reveal = Some((at, reveal));
        self
    }

    fn handle(&self, global: &GlobalElementId, window: &mut Window, cx: &mut App) -> Retained {
        window.with_element_state(global, |retained: Option<Retained>, window| {
            let retained = retained.unwrap_or_else(|| {
                let handle = TextSelectionHandle::new(self.text.clone(), cx);
                let refresh = Rc::new(handle.refresh_window_on_change(window, cx));
                Retained { handle, refresh }
            });
            let used = Retained {
                handle: retained.handle.clone(),
                refresh: Rc::clone(&retained.refresh),
            };
            (used, retained)
        })
    }
}

/// The areas that cover a selection from `start` to `end`: the rest of the first line, the
/// lines between and the beginning of the last one.
fn covered(
    start: Point<Pixels>,
    end: Point<Pixels>,
    bounds: Bounds<Pixels>,
    line: Pixels,
) -> Vec<Bounds<Pixels>> {
    let from_to = Bounds::from_corners;
    if start.y == end.y {
        return vec![from_to(start, point(end.x, end.y + line))];
    }
    let mut areas = vec![from_to(start, point(bounds.right(), start.y + line))];
    if end.y > start.y + line {
        let between = point(bounds.left(), start.y + line);
        areas.push(from_to(between, point(bounds.right(), end.y)));
    }
    areas.push(from_to(
        point(bounds.left(), end.y),
        point(end.x, end.y + line),
    ));
    areas
}

impl Element for Selectable {
    type RequestLayoutState = <InteractiveText as Element>::RequestLayoutState;
    type PrepaintState = (Hitbox, <InteractiveText as Element>::PrepaintState);

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    // The text inside is drawn by hand, so nothing else tells a screen reader of it.
    fn a11y_role(&self) -> Option<Role> {
        Some(if self.heading > 0 {
            Role::Heading
        } else {
            Role::Label
        })
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        // Windows names a plain text by its value, a heading by its label.
        node.set_label(self.text.to_string());
        node.set_value(self.text.to_string());
        if self.heading > 0 {
            node.set_level(usize::from(self.heading));
        }
    }

    fn request_layout(
        &mut self,
        global: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.inner.request_layout(global, inspector, window, cx)
    }

    fn prepaint(
        &mut self,
        global: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let inner = self
            .inner
            .prepaint(global, inspector, bounds, state, window, cx);
        if let Some((at, reveal)) = &self.reveal
            && let Some(place) = self.layout.position_for_index(*at)
        {
            reveal(place.y, window, cx);
        }
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        if let Some(global) = global {
            let handle = self.handle(global, window, cx).handle;
            let registration = TextSelectionRegistration::new(hitbox.clone(), bounds)
                .with_text_bounds(vec![bounds])
                .with_rendered_element(&handle, window, cx)
                .with_document_order(self.order);
            handle.register(registration, window, cx);
        }
        (hitbox, inner)
    }

    fn paint(
        &mut self,
        global: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        (_, inner): &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(global) = global {
            let handle = self.handle(global, window, cx).handle;
            let run = TextSelectionRun::new(self.text.clone(), self.layout.clone(), bounds)
                .with_document_order(self.order);
            let projection = handle.update_runs(&[run], cx);
            for range in projection.ranges().iter().flatten() {
                let ends = (
                    self.layout.position_for_index(range.start),
                    self.layout.position_for_index(range.end),
                );
                if let (Some(start), Some(end)) = ends {
                    let line = self.layout.line_height();
                    for area in covered(start, end, self.layout.bounds(), line) {
                        window.paint_quad(fill(area, self.color));
                    }
                }
            }
        }
        self.inner
            .paint(global, inspector, bounds, state, inner, window, cx);
    }
}
