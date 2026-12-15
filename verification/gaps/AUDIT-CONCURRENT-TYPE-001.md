# AUDIT-CONCURRENT-TYPE-001: concurrent audit log type rejected

- **Category:** load acceptance / audit configuration behavior.
- **Status:** Open; Rust now accepts both supported routing modes and exposes the selected typed mode to the caller-provided audit sink. It does not implement concurrent storage or create directories.
- **Found on:** native v3.0.17 comparison at `d44512311803d51171f63cef1c68d325dae4e5e6`; comparison comment #7722035779.
- **Input:** `SecRuleEngine On\nSecAuditLogType Concurrent\n` (with a synthetic local destination only in destination-enabled tests).
- **Native:** public `RulesSet::load` accepts Concurrent; Rust `Engine::load` rejected it as unsupported.
- **Scope:** type acceptance and propagation through existing caller-owned `AuditSink` API only. Real ModSecurity concurrent storage-directory semantics are not implemented; no paths are opened and no records are written except to an in-memory test sink.
- **Regression:** `audit_log_type_configures_caller_owned_dispatch` verifies Serial/Concurrent mode propagation and dispatch; invalid type rejection and absent/default destination behavior are covered. `repeated_audit_log_type_directives_use_last_value_in_both_orders` checks the Rust public loader's effective mode for both repeated-directive orders. This repeated-directive behavior has not been independently compared with native v3.0.17; the native comparison recorded above covers acceptance of a single Concurrent directive only.
- **Follow-up:** full Concurrent directory hierarchy, file format, index/locking and storage lifecycle require a separately scoped implementation; do not treat typed mode propagation as complete storage compatibility.
