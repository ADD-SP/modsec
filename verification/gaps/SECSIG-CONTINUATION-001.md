# SECSIG-CONTINUATION-001: Component signature quoted continuation

- Category: semantic discrepancy
- Status: implementation published; independent review pending
- Scope: `SecComponentSignature` loader continuation handling. A physical-line continuation inside its quoted signature value is accepted; a continuation before the opening quote remains rejected. No claim for other directives or general quoted-value continuation policy.
- Discovery SHA: `42935a08cc2bf89949badfa62ad773b26e7212ff`
- Related PR: #373; fix head `2762f2b4b99e4b073c89d3631d9356e6565be069`.
- Root cause: loader continuation handling did not use the source-map physical origin to distinguish a split before the opening quote from a split within the quoted signature value.
- Exact comparison: public isolated v3.0.17 comparison is recorded in PR #363 comment `7723468540`; raw inputs, observations and commands are retained in artifact `67900063-307d-47e3-9feb-0d3ac8474bf2`. The comparison used the unmodified native loader and Rust loader for direct and included-child inputs, one-line control, pre-value split, inside-quoted split, and a continued `REQUEST_METHOD` SecRule control.
- Native observations: native rejects the pre-value split (reported at line 2, column 24) and accepts the inside-quoted split; Rust before the fix rejected both. Direct and include-child outcomes agreed. The one-line control and continued method rule were accepted by both. The distinct pre-value rejection and existing error behavior are preserved.
- Stored-value limitation: Rust public `component_signatures()` reports `LocalCheck/1.0` for the input `"Local\\\n  Check/1.0"`. The cited native comparison did not independently inspect the stored native value; no native stored-value equivalence is claimed.
- Corrective implementation: use source-map physical origins to permit continuation within the quoted component signature while retaining rejection when the split precedes the opening quote. `SecRule` quote policy is unchanged.
- Permanent regression: loader tests cover pre-value rejection, in-value acceptance and stored Rust value, direct/include loading, and the continued SecRule control. Original #339 byte-identical split control remains cited in the PR evidence.
- Validation: `cargo test --workspace --locked`, focused component-signature/source-range tests, `cargo clippy --workspace --all-targets --locked -- -D warnings`, and `cargo +nightly fmt --all -- --check` passed on the published implementation. Independent review remains pending.
