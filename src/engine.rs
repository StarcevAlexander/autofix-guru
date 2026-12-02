use crate::rule::{Match, Plan, Rule};
use std::collections::BTreeSet;

/// The rule registry and fix runner.
#[derive(Debug, Clone, Default)]
pub struct Engine {
    rules: Vec<Rule>,
}

impl Engine {
    /// Creates an empty engine.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a rule to the registry (order = application order).
    pub fn with_rule(mut self, rule: Rule) -> Self {
        self.rules.push(rule);
        self
    }

    /// Enables or disables a rule by id, returning whether it existed.
    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> bool {
        for rule in &mut self.rules {
            if rule.id == id {
                rule.enabled = enabled;
                return true;
            }
        }
        false
    }

    /// The registered rule ids in order.
    pub fn rule_ids(&self) -> Vec<String> {
        self.rules.iter().map(|rule| rule.id.clone()).collect()
    }

    fn active_rules(&self) -> impl Iterator<Item = &Rule> {
        self.rules.iter().filter(|rule| rule.enabled)
    }

    /// Dry-run: computes every match the enabled rules would make.
    pub fn plan(&self, source: &str) -> Plan {
        let mut matches = Vec::new();
        for rule in self.active_rules() {
            for (start, end) in rule.pattern.find_all(source) {
                matches.push(Match {
                    rule_id: rule.id.clone(),
                    start,
                    end,
                    removed: source[start..end].to_string(),
                    inserted: rule.replacement.clone(),
                    line: line_of(source, start),
                    column: column_of(source, start),
                });
            }
        }
        matches.sort_by_key(|m| (m.start, m.end));
        Plan { matches }
    }

    /// Applies the planned matches to `source`, skipping overlapping ones.
    /// Returns the fixed text and the number of replacements made.
    pub fn apply(&self, source: &str, plan: &Plan) -> (String, usize) {
        let mut skipped: BTreeSet<(usize, usize)> = BTreeSet::new();
        let mut output = String::with_capacity(source.len());
        let mut cursor = 0usize;
        let mut applied = 0usize;
        for planned in &plan.matches {
            if planned.start < cursor {
                skipped.insert((planned.start, planned.end));
                continue;
            }
            output.push_str(&source[cursor..planned.start]);
            output.push_str(&planned.inserted);
            cursor = planned.end;
            applied += 1;
        }
        output.push_str(&source[cursor..]);
        let _ = skipped;
        (output, applied)
    }

    /// Dry-run + apply in one call. Rules run one after another over the
    /// evolving text (later rules see earlier replacements); the returned
    /// plan is the dry-run report against the original source.
    pub fn fix(&self, source: &str) -> (String, Plan, usize) {
        let plan = self.plan(source);
        let mut current = source.to_string();
        let mut applied = 0usize;
        for rule in self.active_rules() {
            let count = rule.pattern.find_all(&current).len();
            if count > 0 {
                current = rule.pattern.replace_all(&current, &rule.replacement);
                applied += count;
            }
        }
        (current, plan, applied)
    }
}

fn line_of(text: &str, position: usize) -> usize {
    text[..position].bytes().filter(|b| *b == b'\n').count() + 1
}

fn column_of(text: &str, position: usize) -> usize {
    let line_start = text[..position]
        .rfind('\n')
        .map(|index| index + 1)
        .unwrap_or(0);
    text[line_start..position].chars().count() + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_rule_replaces_all_occurrences() {
        let engine = Engine::new().with_rule(Rule::literal("double-space", "  ", " "));
        let (fixed, plan, applied) = engine.fix("a  b  c");
        assert_eq!(applied, 2);
        assert_eq!(fixed, "a b c");
        assert_eq!(plan.len(), 2);
    }

    #[test]
    fn regex_rule_matches_every_hit() {
        let engine = Engine::new().with_rule(Rule::regex("var-to-let", r"\bvar\s+", "let "));
        let (fixed, plan, applied) = engine.fix("var x = 1; var y = 2;");
        assert_eq!(applied, 2);
        assert_eq!(fixed, "let x = 1; let y = 2;");
        assert_eq!(plan.rule_ids(), vec![String::from("var-to-let")]);
    }

    #[test]
    fn reports_line_and_column() {
        let engine = Engine::new().with_rule(Rule::literal("bad", "bad", "good"));
        let plan = engine.plan("ok\nstill ok\nbad here");
        assert_eq!(plan.matches.len(), 1);
        let only = &plan.matches[0];
        assert_eq!(only.line, 3);
        assert_eq!(only.column, 1);
    }

    #[test]
    fn dry_run_does_not_mutate() {
        let engine = Engine::new().with_rule(Rule::literal("old", "old", "new"));
        let plan = engine.plan("old old");
        assert_eq!(plan.len(), 2);
        let (fixed, applied) = engine.apply("old old", &plan);
        assert_eq!(fixed, "new new");
        assert_eq!(applied, 2);
    }

    #[test]
    fn overlapping_matches_skip_later() {
        let engine = Engine::new()
            .with_rule(Rule::regex("wide", r"\bab\w*", "X"))
            .with_rule(Rule::regex("narrow", r"\babc", "Y"));
        let (fixed, plan, applied) = engine.fix("abc");
        assert!(crate::rule::has_overlaps(&plan));
        assert_eq!(applied, 1, "the overlapping later match must be skipped");
        assert_eq!(fixed, "X");
    }

    #[test]
    fn disabled_rules_do_not_match() {
        let mut engine = Engine::new().with_rule(Rule::literal("gone", "old", "new").disabled());
        let plan = engine.plan("old old");
        assert!(plan.is_empty());
        assert!(engine.set_enabled("gone", true));
        assert_eq!(engine.plan("old old").len(), 2);
        assert!(!engine.set_enabled("missing", true));
    }

    #[test]
    fn rules_apply_in_registry_order() {
        let engine = Engine::new()
            .with_rule(Rule::literal("first", "a", "b"))
            .with_rule(Rule::literal("second", "b", "c"));
        let (fixed, _, _) = engine.fix("a");
        assert_eq!(fixed, "c", "later rules see earlier replacements");
    }

    #[test]
    fn fix_is_idempotent_when_replacements_stabilize() {
        let engine = Engine::new().with_rule(Rule::literal("spaces", "  ", " "));
        let first = engine.fix("x  y");
        let second = engine.fix(&first.0);
        assert_eq!(second.0, first.0);
        assert_eq!(second.2, 0);
    }
}
