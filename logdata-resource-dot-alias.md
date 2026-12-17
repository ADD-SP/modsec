# Retained logdata RESOURCE member aliases

Retained rule `logdata` supports both `%{RESOURCE:label}` and the qualified dot alias `%{RESOURCE.label}`. The alias resolves the literal member `label` from the transaction's selected RESOURCE collection. Missing or unavailable members expand as empty, consistent with the existing colon form. This does not imply support for dotted member names or other macro families.

## Compatibility evidence

The public v3.0.17 observation is recorded in `verification/gaps/LOGDATA-RESOURCE-DOT-ALIAS-001.md`. The Rust regression verifies both spellings and a subsequent ordinary RESOURCE read. Paired native verification of this patch remains pending; this is not a claim of complete compatibility.
