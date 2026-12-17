# T-2508: residual ordinary Base64 conversion review

## Scope and disposition

Evidence-only FAST follow-up to #1200 and `UNIT-TRANSFORM-001`, on assigned
revision `e9ec6c860894045d3c6b35faa2c56e82604de12c`. No production, test,
dependency, API, FFI or unsafe code changes. No directly or indirectly affected
§6.4 objects. Existing assertions and entry points remain unchanged.

Only zero-based record 5 of the installed official `base64Decode.json` was
inspected as inert JSON data, after checking the file against the verified
3.0.17 release archive. It includes a non-layout escape spelling between two
encoded text segments. Its interpretation is outside this increment's ordinary
fruit-layout scope. The original was left untouched and **not executed**;
no official driver or fixture adapter was run. This observation is not a
confirmed engine discrepancy, nor grounds to close the historical row.

The allowed fallback compares generated known fruit text only. The native
adapter calls released `Base64Decode::transform` directly; the Rust transport
calls the public conversion API. Neither side loads rules or transactions.
`comparisons.jsonl` records every exact synthetic input, expected output,
both return-byte observations and equality. Raw stdout/stderr are retained.
All hex represents the visible ASCII inputs or fruit output, not undisclosed data.

## Results and limits

246 comparisons, zero differences, all outputs equal the generating fruit label.
Labels: `fig`, `pear`, `apple`, `banana`, `apricot`, `mulberry` (3–8 ASCII bytes).
For each correctly padded encoding, insert LF, CRLF, space+LF or two-spaces+CRLF
at every position from start through end, including between padding
characters; also test plain input and terminal spaces. Empty input and empty
line layout are included. Inputs are generated explicitly in `compare.py`.
Released `base64.c` accepts line layout before counting alphabet/padding
characters, consistent with these observations. No correction is justified
within the tested scope; the pre/post implementation is identical.

This is not exhaustive Base64 compatibility evidence. No original record replay,
escape interpretation, non-layout malformed inputs, opaque/binary material,
security behavior, policies, traffic, random testing or official suite execution
is included. `UNIT-TRANSFORM-001` remains uninvestigated for record 5. No new
confirmed discrepancy or fixture-specific workaround is introduced.

## Reproduction and provenance

Run from repository root (this PR changes evidence only):

```sh
c++ -std=c++17 -I/opt/modsecurity-3.0.17 -I/opt/modsecurity-3.0.17/headers \
  verification/gaps/BASE64-LINE-LAYOUT-001/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/t2508-native
cargo build -p modsec-unit-replay --locked
python3 verification/gaps/T-2508-base64-ordinary/compare.py
cargo test -p modsec --lib base64_decode --locked
```

The adapter is reused unchanged from earlier public evidence, not an official
driver or an instrumented library. `environment.txt` records tool and library
provenance; `native.stderr` reports the loaded 3.0.17 runtime.
`source-check.txt` records exact equality of the selected fixture file and
three relevant sources against the release archive. The selected fixture
content is not fed to either conversion interface. Cargo settings are inherited
without RUSTFLAGS overrides. The targeted command ran three existing
normal/boundary/error/Ext regression tests, all passed. Build and regression
commands are independent of the comparison assertion.
