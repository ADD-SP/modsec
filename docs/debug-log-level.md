# Disabled debug configuration

The loader accepts `SecDebugLogLevel 0` as the disabled-debug setting. It creates no debug sink and performs no I/O. This does not disable retained rule messages or alter their delivery to the host. Nonzero, negative, malformed, and empty values are rejected: operational debug levels are not implemented.
