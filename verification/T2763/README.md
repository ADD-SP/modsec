# T-2763: native verification operators, first engine slice

Baseline: `d5299ef1dba7061db57e39222aa986e0bbfc9c1e`.

## Design and supported scope

Implement case-insensitive `@verifyCC` admission, literal PCRE2 compilation,
DOTALL/MULTILINE, optional backend JIT, overlapping full-subject searches, ASCII
Luhn checking, negation, transformations, and capture of only the selected full
match in TX.0. There is deliberately no number-length or issuer restriction:
this is the upstream checksum operator, not a payment/credential validation
service. The examples use tiny synthetic strings only (e.g. `18`, `19`, `118`).
The empty operand is rejected by the rule loader. Empty subjects never match.
Patterns stay fixed across transaction macro expansion, as in upstream.

The existing private compiled-regex representation carries a verifyCC mode;
all evaluator dispatch paths therefore retain the established capture/error/
negation policies. Public Regex constructors still create ordinary regexes.
No public API, dependency, lockfile, native shim or unsafe contract is changed.
Checksum arithmetic remains bounded independently of subject length.

## Reference investigation

Read unmodified `/opt/modsecurity-3.0.17/src/operators/verify_{cc,ssn,svnr,cpf}.{cc,h}`,
`src/utils/regex.cc`, and scanner/parser productions in `src/parser/`.
All four spellings are registered without optional-component guards. The local
installed PCRE2 profile is recorded in `environment.txt`; no unsupported-feature
profile is needed to explain the missing Rust operators.

`native.cpp` is a standalone client of the installed unmodified C++ public API,
not instrumentation. `native.stdout`/`native.stderr` are raw observations. The
client checks expected results and exits nonzero on disagreement. It exercises
positive/negative checksum controls, overlap, empty input/operand, formatting,
no digits, case-insensitive spelling, negation and capture-group suppression.
The capture case uses subsequent TX rules, not internal state inspection.
These observations establish only the fields actually printed; they are NOT
an independent comparison of every logging/phase/variable observable.

## Reproduction

```sh
c++ -std=c++17 verification/T2763/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/T2763-native
/tmp/T2763-native > /tmp/T2763-native.stdout 2> /tmp/T2763-native.stderr
cargo test -p modsec --lib --test phase1 --locked
cargo test --workspace --locked
cargo run -p modsec --example three_transactions --locked
cargo +nightly fmt --all -- --check
cargo clippy -p modsec --all-targets --locked -- -D warnings
```

## Held / remaining gaps

- `verifySSN`, `verifyCPF`, `verifySVNR` remain explicitly rejected by Rust. Native
  load-only acceptance is observed; native execution is **held**, not passed or
  compatible. They require their distinct reverse `searchAll`/capture-group and
  per-suffix search behavior, not reuse of CC's full-subject offset search.
- Full four-operator compatibility, optional PCRE1 profile, runtime resource-error
  alignment, every target/action/chain combination and complete log comparison
  are **held**, not passed or compatible.
- Private component checks of NUL, non-UTF8, anchors, empty regex matches and
  long synthetic subjects are Rust self-tests only; corresponding native
  observations are **held**. No external operations or official fixture edits.
- Independent compatibility verification and dedicated indirect regex Safety
  assessment are required separately; ordinary tests are not Safety evidence.
