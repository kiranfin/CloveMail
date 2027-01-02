//! What the system is set to for those who need the screen calmer or clearer. Each app asks
//! its own system, the views only see the answer.

/// The two settings of the system the app follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Comfort {
    /// Whether the system shows animations.
    pub animations: bool,
    /// Whether high contrast is on.
    pub high_contrast: bool,
}

impl Default for Comfort {
    fn default() -> Self {
        Self {
            animations: true,
            high_contrast: false,
        }
    }
}
