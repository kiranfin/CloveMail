//! Rules of one address: what is looked at in a new mail and what is then done with it. What
//! is typed into a rule names people and subjects, so nothing here writes it out when it is
//! debug printed.

mod evaluate;
mod model;

pub use evaluate::{Facts, evaluate};
pub use model::{
    Addressed, Compare, Condition, Deed, Matching, Part, Rule, RuleDefinition, RuleError, RuleId,
};
