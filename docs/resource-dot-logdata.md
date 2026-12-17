# RESOURCE dot-form retained logdata

Retained `logdata` expansion accepts the literal qualified form `%{RESOURCE.member}` as an alias for the existing `%{RESOURCE:member}` form. The member spelling is case-insensitive, and the name after the separator is treated as one literal member—not split on further dots. Only the `RESOURCE` family receives this alias; it does not extend other macro families or dynamic `initcol` behavior. The value reflects the transaction's selected RESOURCE collection when expansion occurs. An unavailable or unstored member expands empty as observed in the paired conformance study; this does not change collection binding or update semantics.

The reproducible evidence and its limits are in [`verification/gaps/LOGDATA-RESOURCE-DOT-ALIAS-001.md`](../verification/gaps/LOGDATA-RESOURCE-DOT-ALIAS-001.md). The measurements are participating-design evidence, not an independent verification or gap closure.
