# IPMATCH-UNIT-PROJECTION-001 / T-2539

- Category: verification fault (constructor projection), not an established production mismatch.
- Status: component projection implemented; independent review/replay pending.
- Discovery/assigned checkout: `cb4776282cb02ceebddf0e7a9df1f31c7f36dbd8`.
- Scope: unchanged v3.0.17 `operators/ipMatch.json`, zero-based ordinal 16,
  plus six fixed synthetic documentation-address controls. All addresses are
  inert numeric strings, never connection destinations. No corpus runner,
  ruleset execution, transaction, network, lookup, external input file, raw
  native interface, instrumentation, or unsafe exercise is involved.

## Input, expectation, initialization and actual results

`original-16.json` preserves the selected original record: parameter
`10.0.0.0/100`, input `10.10.10.11`, expected boolean 0. The unchanged original
unit harness ignores the return of `op->init(t.filename, &error)` and then
calls evaluation. The native `IpMatch::init` delegates directly to
`m_tree.addFromBuffer(m_param, &e)`; evaluation delegates to `m_tree.contains`.
The native probe calls precisely these public in-memory string component
methods on a fresh value-owned `IpTree`. It does not run the whole original
harness or claim native rule/transaction execution.

Both native and Rust initialization fail for ordinal 16; both real component
evaluations return false, satisfying the original boolean expectation.
The existing strict Rust adapter returns `invalid_ipmatch_parameter`, and
`IpMatch::parse` still rejects. An initialization failure is not a boolean
observation and not successful production admission.

`paired.tsv` separates expected evaluation, both initialization results and
both actual evaluations for every row. Raw `native.stdout`, `native.stderr`
and `rust.stdout` are retained. The partial-prefix control is important:
`192.0.2.0/24,198.51.100.0/100` initializes unsuccessfully yet matches
`192.0.2.1` on both implementations. Thus the route does not fabricate an empty
matcher or hardcode false after an error. Parsing stops at the first failure
and retains actual preceding insertions. Successful /24, outside /24, /32,
empty list and invalid /100 controls cover normal, boundary and failure paths.
The official expectation exists only for original-16; control expectations
are explicit known answers, not claims about additional official cases.

## Shared design and limits

`IpMatch::parse` and the feature-gated `initialize_component` call the same
initializer and use the unchanged evaluator. `parse` returns the matcher only
on success. Only the verification crate enables `verification-components`;
feature unification does not relax production parsing, protected by a public
loading rejection test (no invalid-rule transactions). The existing strict
adapter route is unchanged. New `component-ipMatch` returns initialization
and evaluation separately. Transport/UTF-8 errors remain errors, not booleans.
No input, fixture ID or expected-result special cases exist in production.
No new dependencies, FFI, unsafe or indirectly affected §6.4 objects: this
refactor uses only existing safe Vec/string/IpAddr parsing and evaluation.
This is bounded component evidence, not general IP syntax compatibility,
full official-suite completion, public native admission measurement, or
whole-engine compatibility. No unsupported grammar is newly admitted.

Existing Git evidence inspected: `VALIDATE-BYTE-RANGE-UNIT-PROJECTION-001.md`
records the analogous ignored initialization at ordinal 3; its distinction is
preserved, not overwritten. No prior ordinal-16 paired projection was found.

## Source/environment and reproduction

Official tar SHA-256:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
`pkg-config` and the native runtime report 3.0.17; dynamic linking resolves
`/usr/local/lib/libmodsecurity.so.3`. Environment is in `environment.txt`.
The two relevant installed sources (`src/operators/ip_match.cc` and
`src/utils/ip_tree.cc`) were byte-compared with their release-tar members,
unchanged. The original harness was read from the tar, not modified or run.

```sh
tar -xOf /opt/modsecurity-v3.0.17.tar.gz \
  modsecurity-v3.0.17/test/test-cases/secrules-language-tests/operators/ipMatch.json | jq '.[16]'
tar -xOf /opt/modsecurity-v3.0.17.tar.gz \
  modsecurity-v3.0.17/test/unit/unit.cc | grep -A13 'struct OperatorTest'
c++ -std=c++17 -I/opt/modsecurity-3.0.17 $(pkg-config --cflags modsecurity) \
  verification/gaps/IPMATCH-UNIT-PROJECTION-001/native.cpp \
  $(pkg-config --libs modsecurity) -o /tmp/t2539-native
/tmp/t2539-native
cargo run -p modsec-unit-replay --locked --quiet < \
  verification/gaps/IPMATCH-UNIT-PROJECTION-001/component-input.tsv
cargo test -p modsec-unit-replay --locked
```

One initial native compile lacked the complete version-class header and
failed before execution; adding its public header fixed it. Saved native
outputs are from the corrected successful build. Tests/build/format/Clippy
are recorded separately in the PR/check receipts, with exact revisions.
