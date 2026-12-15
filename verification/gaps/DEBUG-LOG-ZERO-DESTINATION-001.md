# DEBUG-LOG-ZERO-DESTINATION-001

- Category: feature delivery (partial)
- Status: implemented; independent review pending
- Scope: `SecDebugLog PATH` open/create during load with debug level zero; filesystem failure classification; zero-level transaction silence; unsupported-level rejection.
- Paired native evidence: participating designer archive `23d4e2bc-725e-4f64-934d-f11132c9c055` (`T-1233-native-debug-log-measurements.tar.gz`). Its `REPORT.md` records v3.0.17 load-time creation of an empty destination at level zero, failure for a missing parent, zero bytes after the ordinary synthetic transaction, and retained rule messages. Replay instructions require a new private temporary root and regenerated destination paths; archived absolute paths must not be reused.
- Rust regression: `crates/modsec/tests/debug_log_level.rs`; creates fresh private temporary destinations per invocation and checks successful creation, zero bytes after a transaction, typed filesystem failure, retained messages, and unsupported levels.
- Reproduction: `cargo test -p modsec --test debug_log_level`.
- Boundary: nonzero diagnostic output is not implemented or claimed. The native evidence is designer evidence, not independent verification.
