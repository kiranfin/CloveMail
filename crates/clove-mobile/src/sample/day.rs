//! The headings the mails are grouped under.

use clove_core::UiLanguage;
use clove_ui::strings::{self, Text};

/// When a mail came, as the list groups it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Day {
    Today,
    Yesterday,
    LastWeek,
    December,
}

impl Day {
    /// The heading, a text of the app and so in the language of the phone.
    pub const fn heading(self) -> Text {
        match self {
            Self::Today => strings::TODAY,
            Self::Yesterday => strings::YESTERDAY,
            Self::LastWeek => strings::PHONE_LAST_WEEK,
            Self::December => strings::LONG_MONTHS[11],
        }
    }

    /// When a mail came, as it stands above it. Only a near day is named before `date`.
    pub fn when(self, date: &str, language: UiLanguage) -> String {
        match self {
            Self::Today | Self::Yesterday => {
                let day = self.heading().in_language(language).to_lowercase();
                format!("{day} {date}")
            }
            Self::LastWeek | Self::December => date.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_headings_follow_the_language() {
        let english = [Day::Today, Day::Yesterday, Day::LastWeek, Day::December]
            .map(|day| day.heading().in_language(UiLanguage::English));

        assert_eq!(english, ["Today", "Yesterday", "Last week", "December"]);
    }

    #[test]
    fn only_a_near_day_is_named_before_the_date() {
        assert_eq!(
            Day::Yesterday.when("17:20", UiLanguage::German),
            "gestern 17:20"
        );
        assert_eq!(
            Day::LastWeek.when("28. Dez.", UiLanguage::German),
            "28. Dez."
        );
    }
}
