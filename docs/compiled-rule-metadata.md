# Compiled descriptive rule metadata

`RuleSet::rule_label(id)` reads immutable descriptive metadata from the finalized ruleset before a transaction exists. It returns a borrowed `RuleLabelLookup`; `RuleLabel.severity` is the per-rule declaration, while `effective_severity` and `severity_origin` report the resolved severity and whether it was explicit, absent, or inherited from that rule's phase default. Accuracy and maturity remain optional numeric declarations. Late `SecDefaultAction` declarations are resolved before readback. This metadata is not copied onto the evaluation path.

```rust
use modsec::{Engine, RuleLabelLookup, RuleSeverityOrigin, Severity};

let rules = Engine.load(concat!(
    "SecRule REQUEST_METHOD \"@streq GET\" \"id:93001,phase:1,pass,severity:4,accuracy:'8',maturity:'7'\"\n",
    "SecDefaultAction \"phase:1,pass,severity:2\"\n",
)).expect("valid rule source");
let RuleLabelLookup::Rule(label) = rules.rule_label(93001) else { panic!("rule not found") };
assert_eq!(label.severity, Some(&Severity::Numeric(4)));
assert_eq!(label.effective_severity, Some(&Severity::Numeric(4)));
assert_eq!(label.severity_origin, RuleSeverityOrigin::Explicit);
assert_eq!((label.accuracy, label.maturity), (Some(8), Some(7)));
```

This is a Rust-only pre-transaction readback API; it does not assert native API parity. The scoped native comparison and its one observed empty-vs-absent retained message/logdata difference are recorded in [`verification/gaps/COMPILED-RULE-METADATA-001.md`](../verification/gaps/COMPILED-RULE-METADATA-001.md). Reproduce Rust comparisons with `cargo test -p modsec --test compiled_metadata_native_fixtures --locked`. Native source, fixtures, outputs and command are in `verification/native/compiled-rule-metadata/`.
