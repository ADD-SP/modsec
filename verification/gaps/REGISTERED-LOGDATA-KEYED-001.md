# Registered keyed provider in retained logdata

- Category: Rust extension capability (not a native compatibility gap)
- Status: implemented; scoped Rust self-test; independent review pending
- Revision: `72ed3b03813f9594e505ab32826f920f164ffd16`
- Input: local synthetic `FRUIT` values only; ordinary matching phase-1 rule with `logdata:'%{FRUIT:PEAR}'`.
- Rust observation: registered family binds the keyed selector; a provider returning keyed `pear=apple` and `plum=plum` yields retained `apple`. `%{FRUIT:pear}` and `%{FRUIT.pear}` are recognized spellings; key matching is ASCII case-insensitive. Existing direct scalar, lazy miss, absent/empty, provider failure, and malformed/unknown macro tests remain in the same target.
- Reproduction: `cargo test -p modsec --test registered_variable_logdata --locked` (6 passed on the recorded revision's source before documentation-only follow-up).
- Native comparison: omitted intentionally. ModSecurity v3.0.17 has no Rust registered-provider interface, so an equivalent custom provider binding cannot be constructed using the native public API; no native equivalent is invented. No native behavior claim is made.
- Boundaries: plain bytes; no chains, response/assignment consumers, policies, interventions, security examples or native/provider parity claims. Multi-member keyed matches produce `RegisteredLogdataShapeError`; provider failures retain `VariableError` cause. Provider invocation is after a successful rule match.
