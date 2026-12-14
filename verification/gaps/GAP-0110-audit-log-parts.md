# GAP-0110: SecAuditLogParts payload semantics incomplete

- Category: functional missing
- Status: partial
- Scope: host-visible audit section projection
- Discovery revision: T-265 implementation

`SecAuditLogParts` selection and mandatory A/Z ordering are implemented, with currently available facts exposed for B (request headers), F (response headers), and I (rule message metadata). The engine does not produce serial audit-log records or a file sink. Request/response bodies (C/G), intermediary/ trailer/file data (D/E/H/J), producer-specific payloads, formatting/escaping, and exact serialization are not implemented. Selected unsupported sections are identified but have no payload. No official v3.0.17 comparison is claimed in this change.
