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
not a before/after delta. The broader prior suite remained 18/25 exact ordered
message matches; eleven ordinary cases still differ on count witness messages,
and five computed-empty cases remain a separate `MissingVariable` limitation.
See the `7c10` Designer report and exact paired source/raw result bundle when
committed; this note does not imply all selector/count combinations are
compatible. Raw 7c10 artifacts were not available to this checkout at
checkpoint `f741824956e9c0cd7becf6d76c24812b2fd7ce1c` and must be retained in
the follow-up evidence commit before merge.

No claim is made for selectors other than the measured ordinary literal
member controls or broader collection semantics. No FFI, unsafe code,
dependencies or §6.4 objects are affected.
