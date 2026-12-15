# Request body rule-facing snapshots

ModSecurity v3.0.17 publishes an empty `REQUEST_BODY` and empty `REQUEST_BODY_LENGTH` during phase 1, including when the host has already attached ordinary `text/plain` bytes. This does not change the transaction's borrowed `request_body()` view. After request-body processing, rule evaluation uses the inspected body: full bytes under the default policy, or only the bounded prefix under `ProcessPartial`. That rule-facing inspected view is retained for later phases; phase-1 scalar expansions remain their original empty snapshots.

A missing body and a present zero-byte body both publish empty values in the measured native cases; direct variable selection still exists and cardinality is one. Do not infer that an empty string is decimal zero. The included native report records stage-by-stage results for phase 1–5 and limits 1024/4, including lengths and host getter differences.

Reproduce the paired native evidence in the supplied reference image by extracting `verification/gaps/evidence/T971-native-request-body-phase-evidence.tar.gz` and running `./reproduce.sh`. Rust permanent coverage: `cargo test --workspace --locked --test request_body_phase_snapshot`. Scope excludes JSON/form origins and response-variable changes.
