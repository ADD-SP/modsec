# UNIQUE-ID-OMITTED-001

- Category/status: semantic difference; mitigated by opt-in API, default difference retained.
- Scope: ordinary synthetic transactions on initialized local v3.0.17 path only.
- Native evidence: artifact `2c09911a-6491-499a-ba2b-07eb7267390d` (SHA-256 `0c59e36662829d9a1290fd67b757856b7745a47fd839992a1eb7a257984a47c2`); standalone client artifact `7ca28e1f-28c2-444e-ad4c-ae0e498e0548`.
- Observation: initialized native transactions synthesize distinct IDs when constructor label omitted; explicit empty stays empty. Interleaved per-transaction UNIQUE_ID, TX assignment, and retained error-log attribution remain associated. Omitting processConnection yields empty rule values in both phases regardless constructor mode, while log attribution can still include constructor/generated ID.
- Rust: default omission remains missing-variable error (existing public behavior); explicit empty remains empty. Additive `Request::with_effective_unique_id` lets host opt into borrowed effective identity without modifying supplied `Request::unique_id()`. Rule/macro identity and `Transaction::unique_id()` use effective identity. No synthesized fallback.
- Permanent tests: `crates/modsec/tests/setvar_unique_id.rs`; initialized-path interleaved transactions, supplied override, empty opt-in and missing default.
- Limits: no host errors, malformed labels, network, or real log sink. Native output discarded from sink; only retained log data inspected. Fix scope is opt-in; native default difference remains.

- Reproducible evidence committed in `verification/evidence/native-unique-id/`: exact public C++ client and rules, build/run commands, initialized and omitted-`processConnection` raw captures, normalization/mapping, environment/source checks, and result checks. `README.md` explains reproduction and evidence limits. The original artifact remains an archival source, not a prerequisite to review.
