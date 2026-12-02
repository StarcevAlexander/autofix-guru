//! Codemod/autofix rule engine: ordered rewrite rules, dry-run plans and
//! applied patches.

pub mod engine;
pub mod rule;

pub use engine::Engine;
pub use rule::{Match, Pattern, Plan, Rule, has_overlaps};
