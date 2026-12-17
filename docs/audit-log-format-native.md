# Native audit log format

The `SecAuditLogFormat` directive name and `Native` value are accepted
case-insensitively and are equivalent to
the default when omitted. The compiled `RuleSet::audit_log_format()` and
configured `AuditDestination::format` expose the effective selection. Native
Serial A/Z serialization remains caller-owned and produces bytes through the
existing public serialization API; selecting a format never opens a path or
creates a sink. Other formats are not implemented and fail explicitly rather
than silently falling back to Native. This increment does not claim full native
audit delivery or formats beyond the measured A/Z serialization.
