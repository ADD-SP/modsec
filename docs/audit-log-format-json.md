# Bounded in-memory JSON audit projection

`SecAuditLogFormat JSON` selects the Rust `AuditLogFormat::Json` setting. Call `Transaction::serialize_audit_json` after logging finalization to obtain compact UTF-8 JSON bytes; it performs no I/O and does not dispatch a sink. This increment intentionally supports only A/Z selection. The object contains the caller-supplied timestamp and transaction label and the transaction's remote/server address and port facts. The boundary field is unused by this JSON projection. Any selected section besides A or Z returns `AuditTextError::UnsupportedSection`; unavailable connection facts and invalid timestamp/UTF-8 are typed errors. Ineligible or unfinished transactions return `None`.

This is a bounded Rust API, not a claim of full ModSecurity JSON schema or general JSON-format compatibility. Native serialization and its framing are unchanged. Use `SecAuditLogParts AZ` to select the supported subset. Synthetic benign inputs only.
