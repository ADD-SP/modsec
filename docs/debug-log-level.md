# Disabled debug configuration

The loader accepts `SecDebugLogLevel 0` as the disabled-debug setting. A `SecDebugLog PATH` directive opens or creates `PATH` during loading, even at level zero. The destination must be writable; failures are returned as `LoadErrorKind::Filesystem`. Ordinary transactions emit no debug bytes at level zero. This does not disable retained rule messages or alter their delivery to the host. Nonzero, negative, malformed, and empty levels are rejected: operational debug output is not implemented.
