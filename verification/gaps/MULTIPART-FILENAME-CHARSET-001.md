# MULTIPART-FILENAME-CHARSET-001

- Category: functionality gap (partial implementation; remains open)
- Discovered at: `ca45270586196326da8efbbea3a56c267666d3da`
- Scope: RFC 5987 `filename*` multipart parameters and the native `MULTIPART_FILENAME_CHARSET` / `MULTIPART_FILENAME_LANGUAGE` variables.
- Native evidence: `verification/T3053/` records a public C++ API probe against ModSecurity v3.0.17. It accepted the charset variables at rule load; `filename*=utf-8''caf%C3%A9.txt` resolved charset `utf-8` and filename `café.txt`; nonstandard `f-8` and `bogus` charset values were preserved; absent language produced no language match; optional `en` language produced `en`; quoted extended parameters did not match charset; bare-plus-extended preferred the extended filename.
- Confirmed discrepancy: Rust previously accepted arbitrary bytes in the charset segment as long as apostrophe separators existed, while v3.0.17 scans only alphanumeric bytes and `!#$%&+-^_`{}~` before requiring the apostrophe (see `src/request_body_processor/multipart.cc`, filename* parsing). Added a colon-containing charset negative control and tightened the parser. The regression asserts neither charset nor language is projected for that malformed parameter.
- Rust change: adds charset/language variable names and keyed/bare resolution from parser-owned metadata captured only from parsed part headers. Existing regressions confirm keyed charset/language, reject header-like text in a part body and malformed extended values, and confirm quoted extended values expose neither charset nor language (matching the pristine native control).
- Remaining scope: general duplicate-part semantics and filename fallback/percent decoding remain unverified; this change does not claim full compatibility. This is not a full compatibility claim.
- This patch does not change independent duplicate-part or filename fallback behavior; previous limitations remain open.
- §6.4: no unsafe code added or modified.
