//! How large the text of a mail is drawn, in percent. A few steps, so that each press of a key
//! is seen.

use serde::{Deserialize, Serialize};

const STEPS: [u16; 8] = [80, 90, 100, 115, 130, 150, 175, 200];
const NORMAL: u16 = 100;

/// The size of the text of mails.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSize(u16);

impl Default for TextSize {
    fn default() -> Self {
        Self(NORMAL)
    }
}

impl TextSize {
    /// One step larger, or the largest.
    #[must_use]
    pub fn bigger(self) -> Self {
        let next = STEPS.into_iter().find(|&step| step > self.0);
        Self(next.unwrap_or(STEPS[STEPS.len() - 1]))
    }

    /// One step smaller, or the smallest.
    #[must_use]
    pub fn smaller(self) -> Self {
        let before = STEPS.into_iter().rev().find(|&step| step < self.0);
        Self(before.unwrap_or(STEPS[0]))
    }

    /// What every size of a mail is multiplied by. A file saying anything else is held within
    /// the steps.
    #[must_use]
    pub fn factor(self) -> f32 {
        f32::from(self.0.clamp(STEPS[0], STEPS[STEPS.len() - 1])) / f32::from(NORMAL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_size_goes_in_steps_and_stops_at_both_ends() {
        let normal = TextSize::default();
        assert_eq!(normal.bigger(), TextSize(115));
        assert_eq!(normal.smaller(), TextSize(90));
        assert_eq!(TextSize(200).bigger(), TextSize(200));
        assert_eq!(TextSize(80).smaller(), TextSize(80));
    }

    #[test]
    fn a_broken_file_cannot_make_the_text_vanish_or_huge() {
        assert!((TextSize(0).factor() - 0.8).abs() < f32::EPSILON);
        assert!((TextSize(u16::MAX).factor() - 2.0).abs() < f32::EPSILON);
    }
}
