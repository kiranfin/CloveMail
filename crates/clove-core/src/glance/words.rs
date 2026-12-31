//! The words of one sentence, and a small way of writing down what to look for in them.

/// How many words a `..` in a pattern may stand for.
const GAP: usize = 10;

/// One word without the marks around it, in small letters.
pub(super) struct Word {
    pub plain: String,
    /// Whether a full stop followed it, as in the date `31.01.`.
    pub dotted: bool,
}

pub(super) fn words(sentence: &str) -> Vec<Word> {
    let keep = |c: char| c.is_alphanumeric() || "$€£".contains(c);
    let words = sentence.split_whitespace().map(|raw| {
        let marks = raw.trim_end_matches([',', ';', ':', '!', '?', ')', '"', '“', '”']);
        Word {
            plain: raw.trim_matches(|c| !keep(c)).to_lowercase(),
            dotted: marks.ends_with('.'),
        }
    });
    words.filter(|word| !word.plain.is_empty()).collect()
}

fn one(wanted: &str, word: &str) -> bool {
    wanted.split('|').any(|wanted| {
        if wanted == "#" {
            word.starts_with(|c: char| c.is_ascii_digit())
        } else if let Some(start) = wanted.strip_suffix('*') {
            word.starts_with(start)
        } else if let Some(end) = wanted.strip_prefix('*') {
            word.ends_with(end)
        } else {
            word == wanted
        }
    })
}

fn from_here(pattern: &[&str], words: &[Word]) -> bool {
    match pattern {
        [] => true,
        ["..", rest @ ..] => {
            let reach = words.len().min(GAP);
            (0..=reach).any(|skip| from_here(rest, &words[skip..]))
        }
        [wanted, rest @ ..] => words
            .split_first()
            .is_some_and(|(word, after)| one(wanted, &word.plain) && from_here(rest, after)),
    }
}

/// Whether one of `patterns` stands somewhere in `words`. A pattern is a row of words, where
/// `a|b` is either, `a*` and `*a` begin or end so, `#` is a number and `..` a few words.
pub(super) fn has(words: &[Word], patterns: &[&str]) -> bool {
    patterns.iter().any(|pattern| {
        let pattern: Vec<&str> = pattern.split(' ').collect();
        (0..words.len()).any(|at| from_here(&pattern, &words[at..]))
    })
}
