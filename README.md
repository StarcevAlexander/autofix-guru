# autofix-guru

**Codemod/autofix rule engine for Rust** — ordered rewrite rules (literal or regex patterns), dry-run plans versus applied patches, per-rule match reports with line/column, positional overlap skipping, idempotence-friendly design and a rule registry with enable/disable. One dependency (`regex`).

## Install

```toml
[dependencies]
autofix-guru = "0.1"
```

## Rules and fixes

```rust
use autofix_guru::{Engine, Rule};

let engine = Engine::new()
    .with_rule(Rule::literal("double-space", "  ", " "))
    .with_rule(Rule::regex("var-to-let", r"\bvar\s+", "let "));

let plan = engine.plan("var x = 1;");        // dry-run: matches only
let (fixed, _, applied) = engine.fix("var x = 1;  var y = 2;");
```

Rules run in registry order — later rules see earlier replacements. `plan()` never mutates; `fix()` is `plan` + `apply`.

## Reports

Every match carries the rule id, byte range, removed/inserted text and the 1-based line and column. Overlapping matches (later rule hitting inside an earlier replacement) are skipped, keeping the output consistent.

## Registry control

`set_enabled(id, false)` silences a rule without removing it; unknown ids return `false`.

## What is verified

Unit tests cover literal and regex matching, multi-occurrence replacement, line/column reporting, dry-run purity, overlap skipping, enable/disable control, registry-order application and idempotence of stabilized replacements.
