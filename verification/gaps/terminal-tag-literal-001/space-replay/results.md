# T-1943 terminal tag space case: paired after-fix observations

Six shared physical files cover the exact minimized public counterexample and a preceding-message/duplicate-tag variant, each at EOF, LF and CRLF. The first three reproduce the public minimized `id:98741` rule exactly; the other three contain `msg:'Thursday'`, two preceding duplicate `quince` tags, and unclosed terminal `tag:'tamarillo extra` plus the literal outer double quote. Both clients were freshly source-built from the preserved adapters and loaded the same paths from the shared manifest.

The full public comment 7782281455 body is preserved in `source/public-7782281455.md`; the exact three minimized physical rules are retained in `inputs/public-space-*`.

Native unmodified installed ModSecurity v3.0.17 and Rust current source each accepted all 6. For the matching PATCH transaction both retain message bytes `Thursday` and ordered tag bytes `quince`, `quince`, `tamarillo extra"` with EOF/LF/CRLF ending respectively included in the final tag. Repeated PATCH and POST/GET nonmatches are recorded in raw outputs. Native reports `ModSecurity v3.0.17 (Linux)` on stderr. Rust run used locked Cargo dependencies and `RUSTFLAGS=-D warnings`.

At pre-fix Rust endpoint 8548b524a8bcd95c0e7f1dc03607804ea4354aec, public #970 comment 7782281455 reports native accepts and Rust rejects this minimized form with `invalid action list`; it also records the space-tag byte result, LF/CRLF acceptance and same difference with preceding `msg:'Thursday'`. The exact public minimized observation and pre-fix report are retained verbatim in the public discussion record referenced in the workspace assignment; no pre-fix raw run is claimed here. The change is bounded to ordinary ASCII space in terminal tag text. Tabs, CR/LF inside the text, controls, percent, colon and backslash remain outside this grammar recovery. This six-case comparison is a bounded fixture, not broad compatibility proof.

Ordered raw `LOAD`, `MSG`, and `TAG` records were compared byte-for-byte after filtering phase return representation and presentation-only records: 186 records per adapter, identical order and content.
