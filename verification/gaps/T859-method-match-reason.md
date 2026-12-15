# T859 — retained ordinary method match reason

- Category: compatibility coverage / typed host-readable match explanation
- Status: implementation added; independent review pending
- Scope: retained ordinary `REQUEST_METHOD` matches for literal `@contains` and literal `@streq` with `t:uppercase`; no observer ABI or message storage change.
- Implemented revision: `41730d100f0f9aad472cc54ef47b5eb666bb9d67`.
- Native reference: unmodified v3.0.17, artifact report `720e9d30-45eb-484c-8919-e65125604a77` (`T859-native-retained-method-report.md`); runnable C++ archive `871e6ab5-5109-4554-842e-4832f05c2d0f`. Report captures commands, fixture, raw outcomes and environment. Native inputs: apple, pineapple, pear, APPLE, apple, pear with URI `/fruit`, HTTP/1.1. Rule loading=5, phase calls=1, no parser errors.
- Measured behavior: ordinary retained match `m_match` reports original method subject and matched value; `@contains apple` on `pineapple` reports `pineapple`, operand `apple`, operator Contains. Uppercase-transformed equality reports original `apple` via m_match while transformed `APPLE` is separately exposed in matched-variable macros. Subject identity is `REQUEST_METHOD`. Later SecAction has empty match macros and original method remains; later pear rule and fresh transactions were exercised.
- Rust regression coverage: `cargo test --workspace --locked`; `crates/modsec/tests/rule_messages.rs` tests positive contains, negative pear, later unconditional message without invented reason, distinct fresh transactions, and uppercase transformed equality retaining both byte forms. Existing exact equality reason is preserved.
- Limits: explanation intentionally omits compound/chained or negated predicates, dynamic operands, non-method variables, and unsupported/custom transformations. No backend/logging sink change.
