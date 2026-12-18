# Multipart boundary leading whitespace and `MULTIPART_STRICT_ERROR`

- **Category/status:** semantic difference; implemented, awaiting independent differential re-verification.
- **Scope:** request-body-parser-multipart.json case 26 only; no claim about other multipart variants.
- **Discovery SHA:** `9c99eb9c5a30043508b8420f4f235af6f318ecb1` (task checkout).
- **Original observable:** native ModSecurity v3.0.17 denies with 403 when a valid multipart body is paired with `Content-Type: multipart/form-data; boundary= 0000` and a phase-2 rule checks `MULTIPART_STRICT_ERROR`. Rust previously continued (HTTP 200): parser consumed the leading whitespace but failed to retain the strict-error fact.
- **Minimal reproduction:** same benign valid body and header, with `SecRule MULTIPART_STRICT_ERROR "@streq 1" "id:209954,phase:2,deny,status:403"`.
- **Permanent regression:** `crates/modsec/tests/request_fields.rs::multipart_whitespace_before_boundary_sets_strict_error_not_quoted_fact`; asserts deny/403 for the whitespace case and Continue for the unquoted `boundary=0000` control. Existing quoted-boundary controls remain covered.
- **Fix:** `crates/modsec/src/multipart.rs` records a leading-value-space parser condition independently, while preserving quoted-boundary strict-error behavior.
- **Reproduction command:** `cargo test -p modsec --test request_fields --locked multipart_whitespace_before_boundary_sets_strict_error_not_quoted_fact`.
- **Self-test:** request_fields suite passed (176 tests) on the published PR head; Clippy passed. Library tests passed (347) before the final compatibility adjustment; not claimed for final head. Independent native differential rerun is outstanding.
- **Evidence/limits:** original comparison is #26 from request-body-parser-multipart.json. The full original case artifact and paired output were not added to this repository record; preserve its source archive unchanged. No external traffic used. Other multipart discrepancies remain out of scope and open.
