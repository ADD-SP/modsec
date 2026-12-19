# T-3357 diagnostic and audit observables

Status: open (partial public projections are available; full v3.0.17
observable parity is not established).

The current Rust API exposes byte-preserving `Transaction::ordinary_log_records`
for retained ordinary server-channel occurrences, plus a bounded configurable
`DebugObservation` stream. It also exposes selected audit-record views and
opt-in Serial/JSON byte serializers. These APIs are intentionally not a claim
of a complete native error-log event stream, complete native debug stream, or
complete audit writer/file lifecycle.

Remaining scope includes native-like structured/original error records beyond
ordinary retained rule messages, debug events/levels and source association not
represented by the bounded observer, complete selected-part and configuration
serialization semantics, and end-to-end Serial/JSON file behavior. Existing
bounded serializers and callback behavior must remain compatible; this gap is
not closed by successful tests of those projections. No synthetic-only input
coverage is evidence of arbitrary-input equivalence.

Reproduction: `cargo test -p modsec --lib --locked --offline`. This exercises
Rust-owned projections only; no native comparison or file-lifecycle parity
claim is made here.
