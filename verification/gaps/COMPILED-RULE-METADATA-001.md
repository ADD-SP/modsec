# COMPILED-RULE-METADATA-001

- Category: functionality/readback
- Status: implementation regression added; native retained-record comparison pending
- Scope: `RuleSet::rule_label` metadata readback for ordinary compiled rules
- Found at: task checkout base `d746803ea779b3503869b239931d71dc2930ff32`
- Expected: finalized rules expose declared and effective severity provenance, accuracy and maturity independently of transaction execution; ordinary retained records remain unchanged.
- Prior behavior: `RuleLabel` exposed phase, message, logdata, tags, version and revision only, despite the compiler retaining severity/accuracy/maturity.
- Reproduction: `cargo test -p modsec --test rule_messages --locked`
- Evidence: task PR regression and Rustdoc; test covers loading, late phase defaults, explicit severity and retained records. Rust-only API shape is not evidence of native API parity.
- Native comparison: pending participating designer's comparison on shared plain configurations.
- Limit: no claim of complete SecLang metadata parity.
