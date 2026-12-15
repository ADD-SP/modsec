# RULE-REV-SETVAR-001: current rule revision in ordinary setvar

**Status:** fixed in `a9a0e339e6d8857eb0422c060ac7453c9d0954fa`; self-tested, awaiting independent review and fixed-main verification.  
**Category:** semantic difference. **Scope:** ordinary matching `SecRule` setvar RHS only.

## Reproduction and paired observation

The supplied unmodified v3.0.17 C++ public-API probe and output are preserved in
`T737-rule-rev-probe.cc`, `T737-rule-rev-native-summary.txt`, and
`T737-rule-rev-native-raw.txt`. The probe exercises logged synthetic fruit
rules, multiple ordered GET/POST/GET transactions, absent, literal `7`,
zero-padded `007` and `Pear` revisions, existing `RULE:id`, previous-value,
non-match and transaction-reset controls. It performs no external requests.
The official result expands exact `%{RULE:rev}` to the current rule's literal
bytes (`7`, `007`, `Pear`), or empty bytes if absent. `RULE:REV` and
`RULE.rev` are distinct spellings and expand empty; key/separator spelling is
not normalized. Earlier rule revision values do not leak into a later rule.

At the triggering revision the Rust ordinary TX assignment path returned an
empty current revision (the participant's reproduction expected the fruit
revision). Root cause: setvar RHS expansion received transaction and match
context, but not the current rule's revision metadata. The fix passes revision
as call-scoped context only from matching rule evaluation and expands only the
documented exact selector in that RHS; known near-spellings map to empty in
this context. No persistent/global state, operator, message, tag, logdata,
SecAction, revision parsing or loading semantics are changed.

## Regression and limits

`crates/modsec/tests/rule_messages.rs::ordinary_setvar_reads_only_its_own_rule_revision`
checks literal and zero-padded current revisions, absent revision, exact
case-sensitive selector, alternate separator, rendered values, no-match and
fresh-transaction isolation. Existing `RULE:id` tests remain intact. This is
focused paired evidence, not a claim of complete compatibility; independent
review/replay and broader compatibility testing remain due.

Reproduce Rust checks with `cargo test -p modsec --test rule_messages --locked`
and `cargo test --workspace --locked`.
