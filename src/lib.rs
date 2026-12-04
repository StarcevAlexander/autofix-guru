#![deny(missing_docs)]

//! Codemod/autofix rule engine: ordered rewrite rules, dry-run plans and
//! applied patches.

/// Rule application pipeline with dry-run plans and patches.
pub mod engine;
/// Rewrite rule and pattern definitions.
pub mod rule;

pub use engine::Engine;
pub use rule::{Match, Pattern, Plan, Rule, has_overlaps};
