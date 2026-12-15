# MATCHED-VARS-LITERAL-KEY-001: keyed plural match variables in chains

- Category: semantic difference
- Status: implementation added; independent review and reference re-verification pending.
- Scope: literal keyed selectors `MATCHED_VARS:<name>` and `MATCHED_VARS_NAMES:<name>` inside the active successful chain. No regex selectors or selector generalization are claimed.
- Discovery SHA: `d4a2066f2c74145f5dd1766c8a28afc68165f47d`.
- Native: public unmodified ModSecurity v3.0.17 accepts `MATCHED_VARS:ARGS:keyI` and `MATCHED_VARS_NAMES:ARGS:keyI`. With two successful chain prefixes for `ARGS:keyI=value` and `ARGS:keyII=other_value`, the keyed value query for either exact full variable key triggers; keyed names query for `ARGS:keyI` triggers. Bare/incomplete key controls do not. Case-varied family/key control `MATCHED_VARS_NAMES:args:KEYI` also triggers. The native command/source are represented by the focused source in `verification/gaps/matched-vars/plural-key-probe.cpp`.
- Rust: compiler accepts a literal selector on these two variable families. Evaluation filters successful chain link contexts by full matched variable name and projects either value or name. No match remains absent; unrelated rules and transactions have no inherited chain-local data.
- Permanent regression: `matched_plural_literal_keys_select_chain_values_and_names` in `crates/modsec/src/lib.rs`; existing plural accumulation/reset regressions retained.
- Remaining boundary: no claim for regex/key wildcard behavior, duplicate key semantics, or arbitrary variable families.
