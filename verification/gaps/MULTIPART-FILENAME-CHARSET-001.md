# MULTIPART-FILENAME-CHARSET-001

- Category: functionality gap (partial implementation; remains open)
- Discovered at: `ca45270586196326da8efbbea3a56c267666d3da`
- Scope: RFC 5987 `filename*` multipart parameters and the native `MULTIPART_FILENAME_CHARSET` / `MULTIPART_FILENAME_LANGUAGE` variables.
- Native evidence: `verification/T3053/` records a public C++ API probe against ModSecurity v3.0.17. It accepted the charset variables at rule load; `filename*=utf-8''caf%C3%A9.txt` resolved charset `utf-8` and filename `café.txt`; nonstandard `f-8` and `bogus` charset values were preserved; absent language produced no language match; optional `en` language produced `en`; quoted extended parameters did not match charset; bare-plus-extended preferred the extended filename.
- Rust change: adds charset/language variable names and keyed/bare resolution from parser-owned metadata captured only from parsed part headers. Regressions confirm keyed charset/language, reject header-like text in a part body and malformed extended values, and confirm quoted extended values expose neither charset nor language (matching the pristine native control).
- Remaining scope: general duplicate-part semantics and filename fallback/percent decoding remain unverified; this change does not claim full compatibility. This is not a full compatibility claim.
- §6.4: no unsafe code added or modified.
