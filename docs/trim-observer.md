# Opt-in trim diagnostics

`Observer::trim_observation_level` defaults to `TrimObservationLevel::Disabled`.
Override it to return `Values` to consent explicitly to sensitive application
bytes in `Observer::on_trim`. Neither `SecDebugLogLevel 9` nor the ordinary host
debug stream enables this signal. See the executable `Observer::on_trim` example.

The bounded implementation reports successfully completed built-in `t:trim`
steps in ordinary non-chain, non-multiMatch request-variable conditions. Each
callback borrows the actual immediate output, changed/no-op status, rule and
transaction ID, phase, configured selector, resolved key, candidate index and
transform index. It runs before the operator and rule outcome; a later failure
does not erase earlier completed steps. No-op trims are included. Cleared,
unreached, removed, absent or failed steps are not invented. Callbacks and consent
queries contain unwinding panics; panic-abort cannot be contained. No callback
payload is retained by the engine or written to its debug files.

This deliberately excludes chains, multiMatch, other evaluator paths, trimLeft,
trimRight and native debug text projection. Values may be secrets: hosts should
minimize retention, access and logging. The enum is consent, not a promise of
complete native level-9 tracing. No changes to transformation semantics or new
dependencies are needed. A shared sequence runner delivers completed steps without
re-executing transformations, including custom providers.

Tests: `cargo test -p modsec --test extension_regressions trim_observer --locked --offline`.
Evidence and remaining gaps: `verification/gaps/trim-observer-001/`.
