//! The few rules of style sheets that are followed: selectors of tags, classes and ids, also
//! one inside another. Everything else, `@media` above all, is left out. A sheet is input of a
//! stranger, so its size, its rules and the work of matching them all have an end.

use std::{cell::Cell, collections::HashMap};

use markup5ever_rcdom::{Handle, NodeData};

use super::{
    css::{rules, sources, without_comments},
    element::attribute,
    style::Style,
};

/// Most selectors that are kept.
const MAX_RULES: usize = 3000;
/// Most compounds of one selector, and classes of one element.
const MAX_PARTS: usize = 8;
const MAX_CLASSES: usize = 32;
/// How many selectors may be tried and elements looked at, for all of one mail.
const MAX_WORK: usize = 2_000_000;

/// What one element has to be, such as `td.head`.
#[derive(Debug, Default)]
struct Compound {
    tag: Option<String>,
    id: Option<String>,
    classes: Vec<String>,
}

#[derive(Debug)]
struct Rule {
    /// The element itself last, those around it before.
    parts: Vec<Compound>,
    specificity: (usize, usize, usize),
    /// Which of the declaration blocks it stands for.
    block: usize,
}

/// What an element is found by.
#[derive(Debug, PartialEq, Eq, Hash)]
enum Key {
    Id(String),
    Class(String),
    Tag(String),
}

/// The rules of all style sheets of a mail.
#[derive(Debug, Default)]
pub(super) struct Sheet {
    blocks: Vec<String>,
    rules: Vec<Rule>,
    index: HashMap<Key, Vec<usize>>,
    work: Cell<usize>,
}

/// The names of an element that selectors ask for.
struct Names {
    tag: String,
    id: Option<String>,
    classes: Vec<String>,
}

fn names(node: &Handle) -> Option<Names> {
    let NodeData::Element { name, .. } = &node.data else {
        return None;
    };
    let classes = attribute(node, "class").unwrap_or_default();
    let classes = classes.split_ascii_whitespace().take(MAX_CLASSES);
    Some(Names {
        tag: name.local.to_string(),
        id: attribute(node, "id"),
        classes: classes.map(str::to_owned).collect(),
    })
}

impl Compound {
    fn fits(&self, names: &Names) -> bool {
        self.tag.as_ref().is_none_or(|tag| *tag == names.tag)
            && self
                .id
                .as_ref()
                .is_none_or(|id| names.id.as_ref() == Some(id))
            && self.classes.iter().all(|c| names.classes.contains(c))
    }

    /// `None` for what is not understood, such as `a:hover` or `a[href]`.
    fn read(text: &str) -> Option<Self> {
        let mut found = Self::default();
        let mut rest = text;
        while !rest.is_empty() {
            let mark = rest.chars().next()?;
            let from = usize::from(matches!(mark, '.' | '#'));
            let end = rest[from..]
                .find(['.', '#'])
                .map_or(rest.len(), |at| at + from);
            let name = &rest[from..end];
            let known = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
            if name.is_empty() || !name.chars().all(known) {
                return None;
            }
            match mark {
                '.' => found.classes.push(name.to_owned()),
                '#' => found.id = Some(name.to_owned()),
                _ => found.tag = Some(name.to_ascii_lowercase()),
            }
            rest = &rest[end..];
        }
        Some(found)
    }
}

/// The node above, if there is one.
fn parent(node: &Handle) -> Option<Handle> {
    let weak = node.parent.take();
    let found = weak.as_ref().and_then(std::rc::Weak::upgrade);
    node.parent.set(weak);
    found
}

impl Sheet {
    /// Reads every `<style>` of the tree, top to bottom.
    pub(super) fn of(tree: &Handle) -> Self {
        let mut sheet = Self::default();
        sheet.add(&sources(tree));
        sheet
    }

    fn add(&mut self, css: &str) {
        for (selectors, block) in rules(&without_comments(css)) {
            let mut used = false;
            for selector in selectors.split(',') {
                if self.rules.len() >= MAX_RULES {
                    return;
                }
                used |= self.rule(selector);
            }
            if used {
                self.blocks.push(block.to_owned());
            }
        }
    }

    /// Keeps one selector for the block that comes next. `false` if it is not understood.
    fn rule(&mut self, selector: &str) -> bool {
        let parts: Option<Vec<Compound>> = selector
            .split_ascii_whitespace()
            .take(MAX_PARTS + 1)
            .map(Compound::read)
            .collect();
        let Some(parts) = parts.filter(|p| (1..=MAX_PARTS).contains(&p.len())) else {
            return false;
        };
        let Some(last) = parts.last() else {
            return false;
        };
        let key = match (&last.id, last.classes.first(), &last.tag) {
            (Some(id), ..) => Key::Id(id.clone()),
            (None, Some(class), _) => Key::Class(class.clone()),
            (None, None, Some(tag)) => Key::Tag(tag.clone()),
            (None, None, None) => return false,
        };
        let count = |of: fn(&Compound) -> usize| parts.iter().map(of).sum();
        let specificity = (
            count(|p| usize::from(p.id.is_some())),
            count(|p| p.classes.len()),
            count(|p| usize::from(p.tag.is_some())),
        );
        self.index.entry(key).or_default().push(self.rules.len());
        self.rules.push(Rule {
            parts,
            specificity,
            block: self.blocks.len(),
        });
        true
    }

    /// Takes one step of the work, `false` once there is none left.
    fn spend(&self) -> bool {
        let done = self.work.get();
        self.work.set(done.saturating_add(1));
        done < MAX_WORK
    }

    /// Whether some rules could not be tried any more.
    pub(super) fn exhausted(&self) -> bool {
        self.work.get() > MAX_WORK
    }

    /// Whether the elements around `node` are what the selector asks for.
    fn surrounds(&self, node: &Handle, outer: &[Compound]) -> bool {
        let mut at = parent(node);
        for compound in outer.iter().rev() {
            loop {
                let Some(node) = at else {
                    return false;
                };
                if !self.spend() {
                    return false;
                }
                at = parent(&node);
                if names(&node).is_some_and(|names| compound.fits(&names)) {
                    break;
                }
            }
        }
        true
    }

    fn matching(&self, node: &Handle) -> Vec<usize> {
        if self.rules.is_empty() {
            return Vec::new();
        }
        let Some(names) = names(node) else {
            return Vec::new();
        };
        let mut keys = vec![Key::Tag(names.tag.clone())];
        keys.extend(names.id.clone().map(Key::Id));
        keys.extend(names.classes.iter().cloned().map(Key::Class));
        let mut found = Vec::new();
        for &at in keys.iter().filter_map(|k| self.index.get(k)).flatten() {
            if !self.spend() {
                break;
            }
            let Some((last, outer)) = self.rules[at].parts.split_last() else {
                continue;
            };
            if last.fits(&names) && self.surrounds(node, outer) {
                found.push(at);
            }
        }
        // The stronger selector wins, among equals the later one.
        found.sort_unstable_by_key(|&at| (self.rules[at].specificity, at));
        found.dedup();
        found
    }

    /// What the sheets and then the `written` style of the element say about it.
    pub(super) fn style_of<'a>(&'a self, node: &Handle, written: &'a str) -> Style<'a> {
        let mut style = Style::default();
        for at in self.matching(node) {
            if let Some(block) = self.blocks.get(self.rules[at].block) {
                style.add(block);
            }
        }
        style.add(written);
        style
    }
}
