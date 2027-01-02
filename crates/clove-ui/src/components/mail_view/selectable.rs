//! Running text that can be marked and copied and whose links can be clicked. GPUI Kit has
//! either of the two, so this puts its selection around the text with links.

use std::{ops::Range, rc::Rc};

use super::{Follow, Reveal, link_hint};
use gpui_kit::{
    A11ySubtreeBuilder, App, Bounds, Element, ElementId, GlobalElementId, HitboxBehavior, Hsla,
    InspectorElementId, InteractiveText, LayoutId, Pixels, Point, Role, SharedString, Subscription,
    TextLayout, Window,
    accesskit::{self, Action, NodeId},
    base::{TextSelectionHandle, TextSelectionRegistration, TextSelectionRun},
    fill, point,
};

/// A link in a text, as a screen reader is told of it.
pub(super) struct Link {
    /// Its bytes in the text.
    pub(super) range: Range<usize>,
    pub(super) target: String,
}

/// What prepaint leaves for later.
pub(super) struct Prepared<Inner> {
    inner: Inner,
    /// Screen pixels per pixel of the layout.
    scale: f32,
    /// The nodes of the links, in their order.
    nodes: Vec<NodeId>,
}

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
    links: Vec<Link>,
    /// What following one of them does.
    follow: Option<Follow>,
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
            links: Vec::new(),
            follow: None,
        }
    }

    /// Has a screen reader find these links and follow them.
    pub(super) fn links(mut self, links: Vec<Link>, follow: Follow) -> Self {
        self.links = links;
        self.follow = Some(follow);
        self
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

/// The rectangle around the bytes `range` of the text, in screen pixels.
fn around(layout: &TextLayout, range: &Range<usize>, scale: f32) -> Option<accesskit::Rect> {
    let start = layout.position_for_index(range.start)?;
    let end = layout.position_for_index(range.end)?;
    let areas = covered(start, end, layout.bounds(), layout.line_height());
    let all = areas.into_iter().reduce(|all, area| all.union(&area))?;
    let at = |pixels: Pixels| f64::from(f32::from(pixels) * scale);
    Some(accesskit::Rect {
        x0: at(all.left()),
        y0: at(all.top()),
        x1: at(all.right()),
        y1: at(all.bottom()),
    })
}

impl Element for Selectable {
    type RequestLayoutState = <InteractiveText as Element>::RequestLayoutState;
    type PrepaintState = Prepared<<InteractiveText as Element>::PrepaintState>;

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

    fn a11y_synthetic_children(
        &mut self,
        prepared: &mut Self::PrepaintState,
        builder: &mut A11ySubtreeBuilder,
    ) {
        for (at, link) in self.links.iter().enumerate() {
            let id = builder.synthetic_node_id(at);
            let words = self.text.get(link.range.clone()).unwrap_or_default();
            let mut node = accesskit::Node::new(Role::Link);
            node.set_label(words.to_owned());
            // The words of a link are the sender's, so the address is told as well.
            node.set_description(link_hint(&link.target).to_string());
            node.add_action(Action::Click);
            if let Some(area) = around(&self.layout, &link.range, prepared.scale) {
                node.set_bounds(area);
            }
            if builder.push_child(id, node) {
                prepared.nodes.push(id);
            }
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
        Prepared {
            inner,
            scale: window.scale_factor(),
            nodes: Vec::new(),
        }
    }

    fn paint(
        &mut self,
        global: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        prepared: &mut Self::PrepaintState,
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
        if let Some(follow) = &self.follow {
            for (&node, link) in prepared.nodes.iter().zip(&self.links) {
                let (target, follow) = (link.target.clone(), Rc::clone(follow));
                window.on_a11y_action(node, Action::Click, move |_, window, cx| {
                    follow(&target, window, cx);
                });
            }
        }
        let inner = &mut prepared.inner;
        self.inner
            .paint(global, inspector, bounds, state, inner, window, cx);
    }
}
