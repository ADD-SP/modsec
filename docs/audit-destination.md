# Audit destination routing

`SecAuditLogType Serial` and `SecAuditLog <destination>` are retained as immutable `RuleSet` metadata. A quoted destination retains its payload, including spaces. Only `Serial` is currently supported; unsupported modes and malformed destinations fail rule loading. A missing destination remains absent. Each loaded ruleset has isolated configuration.

The engine does not open the configured destination or perform filesystem/network I/O for audit output. Hosts may inspect `RuleSet::audit_destination()` and call `Transaction::dispatch_audit_record` with a caller-produced record and an `AuditSink` they control. Dispatch occurs only when the transaction's audit decision is eligible and a destination is configured. Record serialization, delivery failures and sink lifecycle remain host responsibilities; this API does not claim native ModSecurity serialization parity.
