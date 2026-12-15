# Outer-quoted SecRule targets

Ordinary `SecRule` target lists may be enclosed in double quotes and may use comma or pipe between targets. Commas within selector keys and regex interiors remain part of those components. Malformed empty list elements are rejected. This increment does not extend the outer quote handling to operator envelopes. The supported cases and current limitations are listed in the [compatibility record](verification/gaps/T1191-outer-quoted-targets.md).
