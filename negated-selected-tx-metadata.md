# Negated pattern-selected TX match metadata

When a pattern-selected TX text comparison succeeds by negation, the selected candidate remains the match context for `%{MATCHED_VAR}` and `%{MATCHED_VAR_NAME}` when no candidate satisfied the underlying positive operator. If a positive candidate exists, its existing context takes precedence. The selector's candidate ordering and the rule's aggregate match result are unchanged.

Regression coverage is in `crates/modsec/tests/labels/tx_regex_numeric.rs`; the bounded evidence record is `verification/gaps/TX-SELECTED-NEGATED-MATCH-METADATA-001.md`.
