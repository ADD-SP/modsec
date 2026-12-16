# RESPONSE-SCALAR-READBACK-001: response scalar projection and host readback

- Category: host API projection / compatibility evidence
- Status: implementation regression present; paired native phase-3/4 evidence pending
- Scope: ordinary exact `RESPONSE_STATUS` and `RESPONSE_PROTOCOL` scalar selectors, and the independent `Transaction::readback` host API. No alias acceptance is claimed.
- Implementation regression: `crates/modsec/tests/status_aliases.rs`, especially `scalar_response_readback_is_phase_independent_and_preserves_bytes` and `host_status_revision_is_after_phase_three_and_visible_to_phase_four`.
- Command: `cargo test --locked -p modsec --test status_aliases`.

The Rust regression checks decimal status projection, raw non-UTF-8 protocol borrowing, present-empty versus unavailable, unsupported alias errors, phase-3 rule projection, phase-4 visibility after a supported host update, and immutability after phase 4. These assertions are Rust implementation evidence only; they are not an independent compatibility comparison.

The required independent paired measurement must use the same synthetic successful 2xx response and ordinary pass/log rules in unmodified ModSecurity v3.0.17 and this Rust implementation, separately recording phase-3 and phase-4 rule-level observations and subsequent host readbacks. Native's public API must be described as actually exposed (not represented as an equivalent Rust host API). This record remains open until exact commands, source/input/environment and raw outputs for both sides are attached. No counts, response media behavior, policy, intervention, or traffic are in scope.
