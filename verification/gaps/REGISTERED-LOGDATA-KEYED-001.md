# Registered keyed provider in retained logdata

- Category: Rust extension capability (not a native compatibility gap)
- Status: implemented; scoped Rust regression evidence; independent review pending
- Revision: `ee964488a845b136580bace13f7133a82320a5bb`
- Input: local synthetic `FRUIT` values only; ordinary matching phase-1 rule with `logdata:'%{FRUIT:PEAR}'`.
- Rust observation: registered family binds the keyed selector; a provider returning keyed `pear=apple` and `plum=plum` yields retained `apple`. `%{FRUIT:pear}` and `%{FRUIT.pear}` are recognized spellings; key matching is ASCII case-insensitive. Existing direct scalar, lazy miss, absent/empty, provider failure, and malformed/unknown macro tests remain in the same target.
- Reproduction: `cargo test -p modsec --test registered_variable_logdata --locked` (9 passed on `ee964488a845b136580bace13f7133a82320a5bb`). Assertions cover a selected member among other members, wrong-name/no selected member, present empty vs present nonempty, duplicate case-insensitive matches and typed shape cause, dot delimiter binding at the first boundary, lazy miss, scalar behavior, callback error/no message, malformed and unknown macro forms, and rule-set reuse/fresh-transaction isolation. Synthetic plain fruit values; pass/log only.
- Native comparison: omitted intentionally. ModSecurity v3.0.17 has no Rust registered-provider interface, so an equivalent custom provider binding cannot be constructed using the native public API; no native equivalent is invented. No native behavior claim is made.
- Boundaries: plain bytes; no chains, response/assignment consumers, policies, interventions, security examples or native/provider parity claims. Multi-member keyed matches produce `RegisteredLogdataShapeError`; provider failures retain `VariableError` cause. Provider invocation is after a successful rule match.
