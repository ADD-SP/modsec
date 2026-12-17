# Unbound RESOURCE member-count follow-up

This is an implementation follow-up to review #6385729860; it is not a paired
native result. The prior paired source package at checkpoint
`502cb1c04aae2fb4a1b1212e846cbf0e9f781f38` measured that native v3.0.17 fires
`&RESOURCE:juice @eq 1` after an ordinary unbound `setvar:resource.juice=plum`,
while Rust then omitted the witness. The value observations matched, but count
parity did not; see `REPORT-502cb.md`, its retained raw outputs and shared
fixtures. This follow-up preserves that limitation and does not claim the
change is compatible until a new exact-head AFTER pair is recorded.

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

Paired AFTER measurement requested from participating Designer agent-5083 for
this exact checkpoint and count controls. Until its source-only report and raw
results are committed, native behavior of this specific count fix remains
unverified. No claim is made for selectors other than the tested ordinary
literal member or for broader collection semantics. No FFI, unsafe code,
dependencies or §6.4 objects are affected.
