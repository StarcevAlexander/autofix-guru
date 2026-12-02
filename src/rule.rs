use regex::Regex;

/// How a rule finds its targets.
#[derive(Debug, Clone)]
pub enum Pattern {
    /// A plain substring search.
    Literal(String),
    /// A regex search.
    Regex(Regex),
}

impl Pattern {
    /// Builds a literal pattern.
    pub fn literal(text: &str) -> Self {
        Pattern::Literal(text.to_string())
    }

    /// Builds a regex pattern (panics on invalid regex — rules are static).
    pub fn regex(source: &str) -> Self {
        Pattern::Regex(Regex::new(source).expect("valid rule regex"))
    }

    /// Replaces every occurrence with `replacement` in a single pass.
    pub(crate) fn replace_all(&self, text: &str, replacement: &str) -> String {
        match self {
            Pattern::Literal(needle) => text.replace(needle.as_str(), replacement),
            Pattern::Regex(regex) => regex.replace_all(text, replacement).into_owned(),
        }
    }

    pub(crate) fn find_all(&self, text: &str) -> Vec<(usize, usize)> {
        match self {
            Pattern::Literal(needle) => {
                let mut out = Vec::new();
                let mut cursor = 0;
                while let Some(found) = text[cursor..].find(needle.as_str()) {
                    let start = cursor + found;
                    let end = start + needle.len();
                    out.push((start, end));
                    cursor = end;
                }
                out
            }
            Pattern::Regex(regex) => regex
                .find_iter(text)
                .map(|matched| (matched.start(), matched.end()))
                .collect(),
        }
    }
}

/// One rewrite rule: find `pattern`, replace with `replacement`.
#[derive(Debug, Clone)]
pub struct Rule {
    /// The stable rule id used in reports.
    pub id: String,
    /// What to search for.
    pub pattern: Pattern,
    /// The replacement text (regex captures are not substituted).
    pub replacement: String,
    /// Whether the rule participates in runs.
    pub enabled: bool,
}

impl Rule {
    /// Builds an enabled literal rule.
    pub fn literal(id: &str, find: &str, replace: &str) -> Self {
        Rule {
            id: id.to_string(),
            pattern: Pattern::literal(find),
            replacement: replace.to_string(),
            enabled: true,
        }
    }

    /// Builds an enabled regex rule.
    pub fn regex(id: &str, find: &str, replace: &str) -> Self {
        Rule {
            id: id.to_string(),
            pattern: Pattern::regex(find),
            replacement: replace.to_string(),
            enabled: true,
        }
    }

    /// Disables the rule.
    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }
}

/// A single planned replacement.
#[derive(Debug, Clone, PartialEq)]
pub struct Match {
    /// The rule id that produced it.
    pub rule_id: String,
    /// The byte range being replaced.
    pub start: usize,
    /// End of the byte range.
    pub end: usize,
    /// The text being removed.
    pub removed: String,
    /// The text replacing it.
    pub inserted: String,
    /// The 1-based line number of the match start.
    pub line: usize,
    /// The 1-based column of the match start.
    pub column: usize,
}

/// The dry-run outcome: which matches would apply, in source order.
#[derive(Debug, Clone, Default)]
pub struct Plan {
    /// Every match across every enabled rule, sorted by position.
    pub matches: Vec<Match>,
}

impl Plan {
    /// How many replacements the plan makes.
    pub fn len(&self) -> usize {
        self.matches.len()
    }

    /// Whether nothing matched.
    pub fn is_empty(&self) -> bool {
        self.matches.is_empty()
    }

    /// The distinct rule ids present in the plan.
    pub fn rule_ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.matches.iter().map(|m| m.rule_id.clone()).collect();
        ids.sort();
        ids.dedup();
        ids
    }
}

/// Positional conflict detection: overlapping matches from different rules.
pub fn has_overlaps(plan: &Plan) -> bool {
    let sorted: Vec<&Match> = plan.matches.iter().collect();
    for window in sorted.windows(2) {
        if window[1].start < window[0].end {
            return true;
        }
    }
    false
}
