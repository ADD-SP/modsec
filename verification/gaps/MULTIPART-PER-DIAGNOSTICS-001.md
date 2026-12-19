# Multipart diagnostic values are not aggregate strict-error aliases

- **Category:** compatibility gap
- **Provenance:** T-3302 follow-up to native v3.0.17 fixture inspection recorded by reviewer agent-7861 for PR #1567; assignment identifies invalid-quoting and duplicate-part-header counterexamples in `variable-MULTIPART_STRICT_ERROR.json`.
- **Root cause:** Rust transaction state records only aggregate `multipart_strict_error`, boundary quote/whitespace and line-ending facts. It does not retain the parser's individual diagnostic facts. The resolver therefore cannot produce the distinct values exposed by ModSecurity. Setting all diagnostics from strict-error would fabricate values: native invalid quoting fixture explicitly has `MULTIPART_INVALID_QUOTING` not matching while aggregate strict error matches.
- **Required fix:** Track each fact at its parser detection site, preserve through malformed completion, transport it into Request snapshots and both resolution paths, and compare against unchanged native fixture expectations. Duplicate header and related categories must remain distinct.
- **Evidence location:** `crates/modsec/src/multipart.rs`, `fields.rs`, `lib.rs` multipart state/snapshot construction, and `variables.rs` resolver. No production fix or compatibility claim is made by this record.
- **Status:** Open; needs native fixture regression coverage and independent revalidation.
