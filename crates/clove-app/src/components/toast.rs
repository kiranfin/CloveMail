//! A short word about something that just happened.

use gpui_kit::{
    AnyElement, App, BoxShadow, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled as _,
    Window, base::TestSupportExt as _, div, point, prelude::FluentBuilder as _, px,
};

use super::{
    ActionButton, Appear, ButtonKind, Inert, QUICK, announced, arrived, shown::shown_lines,
};
use crate::theme;

/// How far a toast slides in from below.
const SLIDE: f32 = 10.;

/// A card with a few words, and a button if there is something to do about it.
pub struct Toast {
    id: &'static str,
    text: SharedString,
    action: Option<ActionButton>,
    /// What a screen reader says instead of the words, for those that keep changing.
    spoken: Option<SharedString>,
}

impl Toast {
    /// Has `spoken` said once, while the words on the card change.
    #[must_use]
    pub fn spoken(mut self, spoken: impl Into<SharedString>) -> Self {
        self.spoken = Some(spoken.into());
        self
    }
}

/// A card with `text`, and a button if there is something to do about it.
pub fn toast(
    id: &'static str,
    text: impl Into<SharedString>,
    action: Option<ActionButton>,
) -> Toast {
    Toast {
        id,
        text: shown_lines(text.into()),
        action: action.map(ActionButton::small),
        spoken: None,
    }
}

/// The card of `toast`. One on its way out is not told of again.
fn card(toast: Toast, told: bool, cx: &App) -> AnyElement {
    let theme = theme::current(cx);
    let c = &theme.colors;
    let shadow = BoxShadow {
        color: c.shadow.into(),
        offset: point(px(0.), px(8.)),
        blur_radius: px(22.),
        spread_radius: px(0.),
        inset: false,
    };
    let action = toast.action;
    // What is said once is the name; the words that change can still be read.
    let (name, detail) = match toast.spoken {
        Some(spoken) => (spoken, Some(toast.text.clone())),
        None => (toast.text.clone(), None),
    };
    let card = div().id(toast.id).test_support();
    let card = card.when_some(detail, StatefulInteractiveElement::aria_description);
    let card = if told {
        announced(card.role(Role::Status).aria_label(name))
    } else {
        card
    };
    card
        // A click on it is not one on what lies below.
        .occlude()
        .max_w(gpui_kit::relative(0.8))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(6.))
        .px(px(14.))
        .py(px(9.))
        .rounded(px(theme.radii.menu))
        .bg(c.float)
        .border_1()
        .border_color(c.line)
        .shadow(vec![shadow])
        .child(div().min_w_0().child(toast.text))
        .children(action.map(|action| div().flex_shrink_0().ml(px(6.)).child(action)))
        .into_any_element()
}

/// How far above the lower edge toasts stand.
pub const TOASTS_LOW: f32 = 36.;
/// The same over a composer, clear of its format bar and one row of attached files.
pub const TOASTS_OVER_COMPOSER: f32 = 96.;

/// What a toast said, to show it a moment longer while it goes.
#[derive(Clone)]
struct Said {
    id: &'static str,
    text: SharedString,
    button: Option<SharedString>,
}

impl Said {
    fn again(&self) -> Toast {
        let button = self.button.clone().map(|label| {
            let id = ElementId::Name(format!("{}-gone", self.id).into());
            ActionButton::new(id, label, ButtonKind::Secondary).small()
        });
        Toast {
            id: self.id,
            text: self.text.clone(),
            action: button,
            spoken: None,
        }
    }
}

#[derive(Default)]
struct Memory {
    shown: Vec<Said>,
    /// Those on their way out, each with a number of its own.
    leaving: Vec<(usize, Said)>,
    count: usize,
}

impl Memory {
    /// Takes in what is shown now. What is not among it anymore is on its way out.
    fn follow(&mut self, now: Vec<Said>) {
        self.leaving
            .retain(|(_, gone)| now.iter().all(|said| said.id != gone.id));
        for said in std::mem::replace(&mut self.shown, now) {
            if self.shown.iter().all(|now| now.id != said.id) {
                self.count += 1;
                self.leaving.push((self.count, said));
            }
        }
    }
}

#[derive(IntoElement)]
struct Toasts {
    cards: Vec<Toast>,
    above: f32,
}

/// A line of its own across the width, so that the card stands in its middle.
fn line() -> gpui_kit::Div {
    div().w_full().flex().justify_center()
}

impl RenderOnce for Toasts {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let memory = window.use_keyed_state("toast-memory", cx, |_, _| Memory::default());
        let now = self.cards.iter().map(|toast| Said {
            id: toast.id,
            text: toast.text.clone(),
            button: toast.action.as_ref().map(ActionButton::label),
        });
        let now = now.collect();
        let leaving = memory.update(cx, |memory, _| {
            memory.follow(now);
            memory.leaving.clone()
        });
        let mut going = Vec::new();
        for (number, said) in leaving {
            let gone = arrived(("toast-out", number), QUICK, window, cx);
            if gone < 1. {
                let card = card(said.again(), false, cx);
                going.push(line().opacity(1. - gone).child(Inert::new(card)));
            } else {
                memory.update(cx, |memory, _| memory.leaving.retain(|(n, _)| *n != number));
            }
        }
        let cards = self.cards.into_iter().map(|toast| {
            let id = ElementId::Name(format!("{}-in", toast.id).into());
            Appear::new(id, line().child(card(toast, true, cx))).rising(SLIDE)
        });
        let cards: Vec<_> = cards.collect();
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(self.above))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.))
            .children(going)
            .children(cards)
    }
}

/// The toasts `above` the lower edge of the parent, the last one lowest, so that none hides
/// another.
pub fn toasts(cards: impl IntoIterator<Item = Toast>, above: f32) -> AnyElement {
    let cards = cards.into_iter().collect();
    Toasts { cards, above }.into_any_element()
}
