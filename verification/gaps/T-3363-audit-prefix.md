# T-3363 — `SecAuditLogPrefix` unquoted operands

- Category: load compatibility gap; status: implementation updated; independent native runtime recheck pending.
- Discovery revision: `d31518c634a7823a07ea1bdd4887cf5a34d106d6`.
- Evidence: artifact `a633e074-0d56-4f45-9aff-9addc95c4d1d` (SHA-256 `03368f58c7acc08a950564c50ce2cd9154f09d54add26be00e5062968ec63e0f`). Probe 2 reports native v3.0.17 `RulesSet::loadFromUri` accepts `SecAuditLogPrefix prefix probe`; Rust rejected it with “requires a quoted string”. Native accepts repeated same/different directives and rejects unsupported `SecAuditLogSerialDir`.
- Root cause: Rust configuration handling required matching outer double quotes, whereas the native scanner accepts an unquoted operand.
- Change: accept a plain operand as-is; retain quoted handling and reject malformed quoted input. Last directive wins by ordinary sequential assignment.
- Runtime semantics evidence: Driver cites T-3355 Probe 1 public-API evidence artifact `451864f0-5a47-4407-b180-4c9693abbe23` (revision `5e908b3a`): native serial output places the literal prefix on each record line, including section boundaries, section contents, and empty lines. Probe 3 report 8034 and native source inspection corroborate line-oriented behavior. This task workspace could not retrieve that shared artifact directly (`artifact unavailable`); behavior is implemented as prefix-on-each-line, with no added prefix to a nonexistent trailing line. Limits: exact runtime verification of this revision against native remains for independent review; evidence establishes behavior pattern, not every malformed-byte edge case.
- Regression: `cargo test -p modsec --test audit_harness configured_serial_audit_prefix_precedes_generated_record`.
