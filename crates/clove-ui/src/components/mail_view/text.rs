//! Running text with its looks and links.

use std::{ops::Range, rc::Rc};

use clove_core::mail_html::{Align, Marks, Paragraph};
use gpui_kit::{
    AnyElement, App, Div, ElementId, FontStyle, FontWeight, HighlightStyle, InteractiveText,
    IntoElement as _, ParentElement as _, SharedString, StrikethroughStyle, Styled as _,
    StyledText, UnderlineStyle, Window, base::TextSelection, combine_highlights, div, px, relative,
};

use super::{
    Painter, aligned, link_hint, rgba,
    selectable::{self, Selectable},
};
use crate::components::{Finding, icon::hint, marked::mark, phone::on_long_press};

/// Brings a height in the window into view, for the match that is stepped to.
pub type Reveal = Rc<dyn Fn(gpui_kit::Pixels, &mut Window, &mut App)>;

/// What is marked in a mail.
#[derive(Clone, Default)]
pub struct InMail {
    /// The words and where they may begin.
    pub finding: Finding,
    /// How many matches stand above the text, such as those in the subject.
    pub before: usize,
    /// The match that is stepped to, counted from the first above the text.
    pub current: Option<usize>,
    /// A sentence to mark, which is brought into view instead of the match.
    pub spot: Option<Spot>,
    /// Called with the place to show while it has to be brought into view.
    pub reveal: Option<Reveal>,
}

/// A piece of one paragraph of a mail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spot {
    /// Which of the paragraphs, in the order they are drawn.
    pub paragraph: usize,
    /// Its bytes in the text of that paragraph.
    pub range: Range<usize>,
}

/// Heights of headings 1 to 6, in pixels.
pub(super) const HEADINGS: [f32; 6] = [24., 20., 17., 15., 14., 13.];

/// The whole text and where each look and each link begins and ends.
struct Runs {
    text: String,
    looks: Vec<(Range<usize>, HighlightStyle)>,
    links: Vec<(Range<usize>, String)>,
}

impl Painter {
    fn look(&self, marks: &Marks) -> HighlightStyle {
        let linked = marks.link.is_some() && !self.inert;
        let link_color =
            (linked && self.ground.ink == self.paper.text).then_some(self.paper.accent);
        let own = marks.color.map(|color| rgba(self.letters(color)));
        HighlightStyle {
            color: own.or(link_color).map(Into::into),
            font_weight: marks.bold.then_some(FontWeight::SEMIBOLD),
            font_style: marks.italic.then_some(FontStyle::Italic),
            underline: (marks.underline || linked).then(|| UnderlineStyle {
                thickness: px(1.),
                ..UnderlineStyle::default()
            }),
            strikethrough: marks.strike.then(|| StrikethroughStyle {
                thickness: px(1.),
                ..StrikethroughStyle::default()
            }),
            ..HighlightStyle::default()
        }
    }

    fn runs(&self, paragraph: &Paragraph) -> Runs {
        let mut runs = Runs {
            text: String::new(),
            looks: Vec::new(),
            links: Vec::new(),
        };
        for span in &paragraph.spans {
            let start = runs.text.len();
            runs.text.push_str(&span.text);
            let range = start..runs.text.len();
            let look = self.look(&span.marks);
            if look != HighlightStyle::default() {
                runs.looks.push((range.clone(), look));
            }
            if let Some(link) = span.marks.link.as_ref().filter(|_| !self.inert) {
                match runs.links.last_mut() {
                    Some((before, same)) if before.end == range.start && same == link => {
                        before.end = range.end;
                    }
                    _ => runs.links.push((range, link.clone())),
                }
            }
        }
        runs
    }

    pub(super) fn paragraph(&mut self, paragraph: &Paragraph) -> AnyElement {
        // One height for the whole paragraph, the largest that any of it asks for.
        let asked = paragraph.spans.iter().filter_map(|s| s.marks.size).max();
        let heading = usize::from(paragraph.heading)
            .checked_sub(1)
            .and_then(|at| HEADINGS.get(at).copied());
        let size = asked.map(f32::from).or(heading);
        let linked = paragraph.spans.iter().any(|s| s.marks.link.is_some());
        let text = self.marked(self.runs(paragraph)).heading(paragraph.heading);
        let words = self.touch.as_ref().map(|_| paragraph.text());
        let mut element = div().w_full().min_w_0().line_height(relative(self.leading));
        if let Some(size) = size {
            element = element.text_size(px(size * self.zoom));
        }
        if paragraph.heading > 0 {
            element = element.font_weight(FontWeight::SEMIBOLD);
        }
        let drawn = placed(element, paragraph.align, linked, text);
        let Some((touch, words)) = self.touch.as_ref().zip(words) else {
            return drawn;
        };
        let hold = Rc::clone(&touch.hold);
        let words = SharedString::from(words);
        let rest = on_long_press(Rc::new(move |window, cx| {
            hold(words.clone(), window, cx);
        }));
        div()
            .relative()
            .w_full()
            .child(drawn)
            .child(rest)
            .into_any_element()
    }

    /// The looks with the found words marked, and where the one stepped to begins.
    fn with_found(&mut self, runs: &mut Runs) -> Option<usize> {
        let ranges = self.found.finding.in_text(&runs.text);
        let mut stepped = None;
        let mut marks = Vec::with_capacity(ranges.len());
        for range in ranges {
            let current = self.found.current == Some(self.met);
            if current {
                stepped = Some(range.start);
            }
            marks.push((range, mark(self.paper.found(current))));
            self.met += 1;
        }
        if !marks.is_empty() {
            let looks = std::mem::take(&mut runs.looks);
            runs.looks = combine_highlights(looks, marks).collect();
        }
        stepped
    }

    /// Marks the sentence if this paragraph holds it, and says where it begins.
    fn with_spot(&mut self, runs: &mut Runs) -> Option<usize> {
        let at = self.paragraph;
        self.paragraph += 1;
        let spot = self.found.spot.as_ref()?;
        if spot.paragraph != at || runs.text.get(spot.range.clone()).is_none() {
            return None;
        }
        let looks = std::mem::take(&mut runs.looks);
        let marked = [(spot.range.clone(), mark(self.paper.found(false)))];
        runs.looks = combine_highlights(looks, marked).collect();
        Some(spot.range.start)
    }

    /// The text with its links, to be marked and copied.
    fn marked(&mut self, mut runs: Runs) -> Selectable {
        let found = self.with_found(&mut runs);
        let spot = self.with_spot(&mut runs);
        // While a sentence is marked, only it is brought into view.
        let stepped = match self.found.spot {
            Some(_) => spot,
            None => found,
        };
        let words = SharedString::from(runs.text);
        let styled = StyledText::new(words.clone()).with_highlights(runs.looks);
        let layout = styled.layout().clone();
        let told = runs.links.iter().map(|(range, target)| selectable::Link {
            range: range.clone(),
            target: target.clone(),
        });
        let told: Vec<_> = told.collect();
        let (ranges, targets): (Vec<_>, Vec<_>) = runs.links.into_iter().unzip();
        let shown = ranges.clone();
        let hints = targets.clone();
        let number = self.id();
        let id = ElementId::from(("mail-text", number));
        let follow = Rc::clone(&self.follow);
        let text = InteractiveText::new(id.clone(), styled)
            .on_click(ranges, move |at, window, cx| {
                // The end of marking words is not a click on them.
                if !TextSelection::has_selection(window, cx) {
                    follow(&targets[at], window, cx);
                }
            })
            .tooltip(move |index, window, cx| {
                let at = shown.iter().position(|range| range.contains(&index))?;
                Some(hint(link_hint(&hints[at]))(window, cx))
            });
        let order = u64::try_from(number).unwrap_or(u64::MAX);
        let color = self.paper.selection.into();
        let selectable = Selectable::new(id, (words, layout), text, order, color)
            .links(told, Rc::clone(&self.follow));
        match (stepped, self.found.reveal.clone()) {
            (Some(at), Some(reveal)) => selectable.revealing(at, reveal),
            _ => selectable,
        }
    }
}

/// Puts the text where the mail wants it. GPUI finds what was clicked as if every text stood
/// at the left, so text with links is moved as a whole instead of being aligned line by line.
fn placed(element: Div, align: Align, linked: bool, text: Selectable) -> AnyElement {
    if !linked || align == Align::Left {
        return aligned(element, align).child(text).into_any_element();
    }
    let element = element.flex().text_left();
    let element = match align {
        Align::Right => element.justify_end(),
        _ => element.justify_center(),
    };
    element
        .child(div().min_w_0().child(text))
        .into_any_element()
}
