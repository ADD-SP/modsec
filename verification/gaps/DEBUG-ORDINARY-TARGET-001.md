# DEBUG-ORDINARY-TARGET-001 — ordinary target-value debug observation

- **Category/status:** observable diagnostic behavior / partially implemented; native comparison outstanding.
- **Scope:** standalone, ordinary, single-selector `REQUEST_METHOD` rules; level-9 RuleProcessing diagnostics only.
- **Discovery SHA:** `af3f3cd160a99943238163890616b6f085bf5cae` (implementation regression work continues in this PR).
- **Original case:** `SecRule REQUEST_METHOD "@streq POST" "id:266530,phase:1,pass,nolog"`, request method `POST`.
- **Reduced/variant cases:** method `GET` (predicate miss), unrelated `TX` rule, observer levels Off and Execution, and method bytes `[0xff, b'x']`.
- **Rust observations:** expected selected-candidate event is `rule:266530: Target value: "POST" (Variable: REQUEST_METHOD)` at level 9, before that rule's result; no such event at Off/Execution, or for the TX rule. Non-UTF-8 bytes render distinctly as escaped ASCII (`"\\xffx"`), rather than lossy replacement characters.
- **Regression/reproduction:** `cargo test -p modsec --test message_logging operator_dispatch --locked --offline`; module in `crates/modsec/tests/message_logging/operator_dispatch.rs`. Full unit suite: `cargo test -p modsec --lib --locked --offline`.
- **Paired native evidence / limits:** not independently obtained for these exact level-9 target-value events in this change. The prior level-4 phase-two ordinary comparison is recorded separately in `DEBUG-PHASE2-ORDINARY-001.md`; it does not establish target-value semantics. Do not treat this gap as closed. Empty/missing candidate behavior and broader selector/rule families remain unverified.
