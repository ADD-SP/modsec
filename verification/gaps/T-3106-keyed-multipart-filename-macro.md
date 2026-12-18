# T-3106: keyed multipart filename macro

- Category: semantic difference; status: fixed in PR, independent confirmation pending.
- Scope: `%{MULTIPART_FILENAME:field}` text macro expansion only. Bare variable, selector resolution, multipart parsing, and charset handling are unchanged.
- Discovery: PR #1470 paired evidence (agent-7471, 2026-12-18), Rust baseline `20d30c0be138b6256d08f649ae542833fae7a238`, native ModSecurity v3.0.17. Keyed selector in a rule message raised `InvalidMacro("MULTIPART_FILENAME:upload")`; native processed the benign `report.txt` fixture normally. Bare selector agreed; missing keyed value and negative bare comparison did not match on both sides. Paired count evidence was inconclusive.
- Regression: `crates/modsec/tests/request_body_contracts/multipart_filenames.rs`, using synthetic multipart field `upload`, filename `report.txt`; includes a keyed message macro.
- Fix: route keyed multipart filename macros through the existing byte-preserving selector resolver, parallel to keyed request-cookie macros.
- Reproduction: `cargo test -p modsec --test request_body_contracts multipart_filename --locked`.
- Evidence limits: independent confirmation after merge remains required; counts were not established by the originating paired run. No upload parsing/charset behavior is claimed.
