# BASE64-LINE-LAYOUT-001: ordinary Base64 line-terminal spaces

- Category: semantic difference.
- Status: fixed locally; independent review and integrated recheck pending.
- Discovery revision: `cf79ced3b9015d8bc4369a1570d68e728172d300`.
- Task: T-2491 (FAST).
- Scope: pure `Base64Decode::transform` / `apply_transformations` on known ordinary ASCII fruit labels and plain layout; no rules or application handling.
- Evidence: [permanent inputs, programs and raw outputs](BASE64-LINE-LAYOUT-001/).

## Observations and root cause

Unmodified released v3.0.17 accepts spaces immediately before LF or CRLF,
as well as at the end of the buffer. The Rust compacting pass permitted only
buffer-terminal spaces. It also preserved whitespace-only input although native
converts valid empty layout to empty output. Original/minimal fruit example:
`Zmln \n` (Base64 for `fig` plus a space and LF): native output `fig`, Rust
output unchanged. Empty boundary ` `: native empty, Rust unchanged.

`before.jsonl` preserves 75 synthetic comparisons with 20 differences;
`after.jsonl` preserves the same 75 inputs with zero differences. Labels are
`fig`, `pear`, `apple`, `banana`, `apricot`, `mulberry` (3–8 bytes), covering
whole quartets and one/two padding characters, omitted padding, LF/CRLF,
line-terminal and interior spaces, leading spaces, tab and bare CR. The original
input is retained on rejected syntax. All data is explicitly generated from
these visible labels; hex in raw output is only a byte-preserving representation.

The fix accepts spaces only when followed by LF, CRLF or end of buffer and lets
empty compacted input produce empty output. It does not change padding/alphabet
logic or `base64DecodeExt`. Permanent library tests retain existing test entry
points and all prior cases. One erroneous local expected value (`YXBwbGU= \n`
unchanged) is corrected to `apple`, based on released-source and native runtime
evidence, not deleted or weakened. New normal/boundary/rejected-layout assertions
cover the six labels and empty layout.

## Source and reproduction

Run from repository root:

```sh
c++ -std=c++17 -I/opt/modsecurity-3.0.17 -I/opt/modsecurity-3.0.17/headers \
  verification/gaps/BASE64-LINE-LAYOUT-001/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/t2491-native
cargo build -p modsec-unit-replay --locked
python3 verification/gaps/BASE64-LINE-LAYOUT-001/compare.py after
cargo test -p modsec --lib base64_decode --locked
```

The existing replay binary is used only as a public conversion API transport;
no official fixtures are read or run. The native adapter calls the released
transformation directly, with no transaction, rules, source modification or
instrumentation. `native-version.txt` records runtime 3.0.17;
`environment.txt` records compiler/dependency environment and archive/library
hashes. `source-check.txt` records exact equality of the relevant installed
sources to the release tarball. Source path:
`others/mbedtls/tf-psa-crypto/utilities/base64.c`, lines 141–173 (space/EOL
validation), reached via `src/utils/base64.cc` and
`src/actions/transformations/base64_decode.cc`.

## Related public gaps and limits

`TX-BASE64-UNPADDED-001`'s ordinary apple control agrees here: omitted padding
remains unchanged; padded text decodes. This does not replace its required
independent integrated recheck. `UNIT-TRANSFORM-001`'s historical
`base64Decode.json#5` entry is an unconfirmed fixture-adapter observation, not a
confirmed native discrepancy. No official fixture was accessed for this task;
these synthetic comparisons neither replay nor close that historical row.
The present confirmed root cause is tracked separately rather than conflated
with a fixture whose original input is outside this task's authorized scope.
No full compatibility, security, detector, binary/opaque data, randomized,
CRS, following-application or transaction behavior claim is made.

No dependencies, public API, FFI or unsafe code are added or modified. The
changed scanner and regression callers are safe Rust. No §6.4 object or contract
is directly or indirectly changed: the result remains an owned or borrowed
valid byte slice under the existing API; native validation code is test-only
and is not linked into the production engine. No Safety substitution is claimed.
The Driver identified only unrelated whole-TX-target PR #1192 on public main
`abbd6b7a815a64c21fc8f2d492afd6270aaac71b` after this assigned fork; no gratuitous
baseline update is included. Merger must assess later deltas at decision time.
