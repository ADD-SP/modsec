# RESPONSE-SCALAR-READBACK-001: response scalar projection and host readback

- Category: host API projection / compatibility evidence
- Status: implementation regression present; author-side paired native phase-3/4 evidence recorded; independent verification pending
- Scope: ordinary exact `RESPONSE_STATUS` and `RESPONSE_PROTOCOL` scalar selectors, and the independent `Transaction::readback` host API. No alias acceptance is claimed.
- Implementation regression: `crates/modsec/tests/status_aliases.rs`, especially `scalar_response_readback_is_phase_independent_and_preserves_bytes` and `host_status_revision_is_after_phase_three_and_visible_to_phase_four`.
- Command: `cargo test --locked -p modsec --test status_aliases`.

The Rust regression checks decimal status projection, raw non-UTF-8 protocol borrowing, present-empty versus unavailable, unsupported alias errors, phase-3 rule projection, phase-4 visibility after a supported host update, and immutability after phase 4. These assertions are Rust implementation evidence only; they are not an independent compatibility comparison.

The paired author measurement uses the same synthetic successful 2xx responses and ordinary pass/log rules in unmodified ModSecurity v3.0.17 and Rust, separately recording phase-3/4 rule projections and subsequent host readbacks. Native APIs are described as actually exposed, not equivalent Rust host readbacks. Exact commands, sources, inputs, environment and raw outputs are attached in the report. Independent reproduction remains pending. No counts, response media behavior, policy, intervention, or traffic are in scope.

## Paired author evidence

The participating-Designer measurement package is preserved in [`evidence/`](evidence/REPORT.md), with sources, shared inputs, raw outputs, normalized comparisons, environment/source integrity, commands, English report, and Chinese summary. Archive SHA-256: `96c42c2731903071aea6d20984c899c02d0e09d0e4e3ad066093a14b1e8dcab9` (40,293 bytes; artifact `e18305b7-9670-4aed-9b57-2993faff5af0`). It tested Rust endpoints `6c277fb9a71819e3cc820b8a91dbf206b28a1928` and `c2cffc6ecb638ebd45d2177afcf9ea446f4c385a`, not this documentation follow-up SHA. Four synthetic cases produced 18 equal common snapshots per endpoint against installed unmodified native v3.0.17; these are snapshot comparisons, not a case-count claim. The detailed report states the API limitations and is explicitly author-side evidence, not independent verification. Reproduction scripts and exact raw outputs are retained. Independent §5.1 review remains necessary.
