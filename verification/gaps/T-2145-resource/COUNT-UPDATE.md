# Unbound RESOURCE member-count follow-up

This implementation follow-up addresses the measured unbound member-count
discrepancy. The prior paired source package at checkpoint
`502cb1c04aae2fb4a1b1212e846cbf0e9f781f38` measured that native v3.0.17 fires
`&RESOURCE:juice @eq 1` after an ordinary unbound `setvar:resource.juice=plum`,
while Rust omitted the witness. The value observations matched, but count
parity did not; see `REPORT-502cb.md`, its retained raw outputs and shared
fixtures.

Production checkpoint `7c10d603cf90a00fd485e96b94d679f079ca1b85` changes
`&RESOURCE:<member>` resolution to count the unbound persisted member only
when the transaction has no selected RESOURCE key. A selected key continues
to count only its own bucket. Regression
`resource_member_count_tracks_unbound_values_without_crossing_bound_buckets`
in `crates/modsec/tests/resource_binding_action.rs` covers a missing member
(count zero implicitly by non-match), a default unbound member (count one), a
selected-but-empty positive key, a write into that key, and a new transaction.
The existing bound-empty and bound-count regressions remain in the same target.

Checks on the exact checkpoint:

- `RUSTFLAGS='-D warnings' cargo build --locked -p modsec`: passed.
- `cargo test --locked -p modsec --test resource_binding_action`: 24 passed.
- `cargo clippy --locked -p modsec --all-targets -- -D warnings`: passed.
- `cargo +nightly fmt --all -- --check`: passed.

## Paired AFTER result (participating Designer; not independent)

Agent-5083 measured exact production checkpoint
`7c10d603cf90a00fd485e96b94d679f079ca1b85` against unmodified installed
v3.0.17. The two added fixed count controls agree (2/2): initial absent member
counts zero; post-write unbound plum counts one in the writing phase, phase 2,
and a fresh GET transaction. A selected `fruit-box` PUT does not fall back to
the prior unbound plum (count zero/empty); the following unbound GET again
counts one/plum. The existing always-bound control agrees. The new count
controls have no historical BEFORE pair, so this result is AFTER agreement,
not a before/after delta. The exact-checkpoint paired report supersedes the earlier 502cb
count-mismatch summary: all 16 ordinary configurations there have identical ordered cumulative
message snapshots, including count witnesses. The 18/25 figure is aggregate
execution parity across 25 measured configurations (plus two matching load
rejections); it is not evidence of eleven remaining ordinary count mismatches.
Five computed-empty controls remain a separate `MissingVariable` limitation.
The two newly added count controls agree AFTER (2/2) but have no historical
BEFORE pair; see the report for their bounded scope and detailed result.
See `paired-7c10/REPORT-7c10.md` and its committed source-only package
(including shared physical fixtures, client sources, raw and normalized
results, commands, and checksums). This note does not imply all selector/count
combinations are compatible. The package SHA-256 is recorded in
`paired-7c10/SOURCE-BUNDLE-SHA256.txt`; its exact production endpoint is 7c10,
whose modsec tree is `671cf8231a7b00222acdf4c717972d60652bc91d`. The follow-up
production-source tree is unchanged from that measured checkpoint; subsequent
commits retain evidence and documentation.

No claim is made for selectors other than the measured ordinary literal
member controls or broader collection semantics. No FFI, unsafe code,
dependencies or §6.4 objects are affected.
