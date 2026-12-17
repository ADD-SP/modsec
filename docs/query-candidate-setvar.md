# Query candidate `setvar` effects

For standalone `SecRule` conditions over `ARGS` or `ARGS_GET`, each matching query argument applies an ordinary scalar TX `setvar` once, in candidate order. Rule truth remains a single OR-reduced match: messages and later rule evaluation are not duplicated. A later rule and the rule's `logdata` observe the final TX value. An unmatched argument does not apply an effect, and transaction state remains isolated.

The regression target `cargo test -p modsec --test ordinary_macro_setvars standalone_argument_candidate_setvar::` covers two distinct query arguments matching `pear`, either-only and neither controls, later selectors/logdata, both supported selectors, and fresh transactions. This scope does not assert chained-rule behavior or unrelated action semantics.
