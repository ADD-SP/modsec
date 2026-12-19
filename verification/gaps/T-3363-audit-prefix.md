# T-3363 — `SecAuditLogPrefix` unquoted operands

- Category: load compatibility gap; status: partially fixed, effective native behavior not yet established.
- Discovery revision: `d31518c634a7823a07ea1bdd4887cf5a34d106d6`.
- Evidence: artifact `a633e074-0d56-4f45-9aff-9addc95c4d1d` (SHA-256 `03368f58c7acc08a950564c50ce2cd9154f09d54add26be00e5062968ec63e0f`). Probe 2 reports native v3.0.17 `RulesSet::loadFromUri` accepts `SecAuditLogPrefix prefix probe`; Rust rejected it with “requires a quoted string”. Native accepts repeated same/different directives and rejects unsupported `SecAuditLogSerialDir`.
- Root cause: Rust configuration handling required matching outer double quotes, whereas the native scanner accepts an unquoted operand.
- Change: accept a plain operand as-is; retain quoted handling and reject malformed quoted input. Last directive wins by ordinary sequential assignment.
- Limit: artifact proves load behavior only. Native emitted audit-prefix bytes for unquoted/repeated operands have not been measured through the public API; do not infer runtime compatibility from this load fix.
- Regression: `cargo test -p modsec --test audit_harness configured_serial_audit_prefix_precedes_generated_record`.
