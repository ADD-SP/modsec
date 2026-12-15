# ARGS-ORDINARY-TARGET-EXCLUSION-001

- Category: functionality missing (confirmed compiled target selection)
- Status: repaired in T-725; independent review/reverification pending
- Scope: ordinary exact-name `ARGS_GET` and `ARGS_POST` target candidates combined with an ordinary named exclusion. Regex expansion and unrelated target families are outside this case.
- Discovery SHA: `36181c57d0c4e8b232b94474f336acb2c2c50437`
- Expected from native v3.0.17: `ARGS_GET|!ARGS_GET:color` retains the query `fruit` values and not `color`; the analogous POST list retains form `fruit` values. Repeated labels remain distinct candidates in source order.
- Native evidence: unmodified ModSecurity 3.0.17 regression runner, `/tmp/t725.json`, command `cd /opt/modsecurity-3.0.17/test && ./.libs/regression_tests /tmp/t725.json`; synthetic URLENCODED POST with `fruit=pear&fruit=apple&color=green`, passive logged phase-2 rules. Runner passed: retained-fruit rule logged; excluded-color rule did not. Exact input is synthetic; it tests no external target.
- Visibility control: native regression rule evaluates ordinary `ARGS_POST` only in phase 2, and Rust public API regression separately asserts phase-1 has no POST messages before phase-2 evaluation. Existing GET phase-1 behavior remains asserted.
- Rust regression: `crates/modsec/tests/request_variable_rules.rs::source_specific_argument_targets_with_named_exclusion_select_values`; checks retained labels, excluded/absent-source negative labels, message order/count and phase visibility with repeated fruit values. GET and POST families tested independently.
- Root cause: compiled candidate selection did not correctly apply source-specific ordinary argument family descriptors alongside named exclusions.
- Fix/verification: reuses generated target-list syntax and typed argument resolution; preserves descriptor order, names/values, duplicate entries, and target updates. Local test/format/build results are recorded in the PR.
- Omitted: regex target expansion; unrelated macros, cap, parsing, chains, and security behavior. Native control for this report is a single focused POST phase-2 fixture, not broad compatibility evidence.
