# Ordinary mixed TX/query label projection (T-2555)

Offline synthetic pass/log fixtures only, using public APIs and unmodified native
3.0.17. No official inputs, instrumentation or external traffic. Baseline:
`a22b9436d463fe9cc5e6675b9a810b471bf0cc52` (includes #1213/#1221).
`before.out` is an actual baseline clean-checkout run of the same public Rust
client and six fixtures: native accepts; Rust rejects. The original reduced
T2536-002 input remains `../tx-pattern-exclusion/other-family.conf`.

## Design and observed results

Reuse the existing PEG-generated target grammar (§3.1), not a new scanner or
parser. Extend the existing TX pattern lowering to one positive TX name pattern,
zero or more ordinary literal `ARGS_GET:key` projections, literal same-family
exclusions and the unrelated scalar `!REQUEST_METHOD`. Literal query keys in
this increment are ASCII alphanumeric/underscore. Other mixed families, quoted
query keys, multiple positive TX patterns, whole-TX unions, count targets and
query name regexes are not established. No dependencies or public API changes.

Admission, selected public context/order and downstream messages are separately
checked. Native and Rust accept all thirteen fixtures. Each reuses the ruleset for
POST/GET/POST, 39 transactions per implementation. Positive targets retain source
order; duplicate literal query values replay in reverse input order. The TX
pattern keeps #1213 order and #1221 literal filtering. Same-family exclusions
apply irrespective of placement; unrelated REQUEST_METHOD excludes no TX values.
The candidate snapshot precedes ordinary TX trail writes. Case-insensitive query
lookup publishes physical key spelling, not the selector's uppercase spelling.

The ordinary trail stores and later echoes each successful candidate's name/value
in order. Public callbacks and retained final message/logdata agree, including
GET's empty TX state and fully empty selections. `comparison.txt` is generated
from raw `*.native.out` and `after.out`; Rust regression assertions additionally
check `tx_get("trail")`. No audit output claim. No blanket selector compatibility
claim; native behavior for negation, chains and multiMatch is not newly established.
Existing error regressions are retained without introducing malformed-input QA.

## Reproduction

Run from repository root with inherited Cargo configuration:

```sh
c++ -std=c++17 verification/tx-mixed-projection/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/tx-mixed-native
for f in verification/tx-mixed-projection/*.conf; do
  /tmp/tx-mixed-native text "$f" > "${f%.conf}.native.out"
done
cargo run -p modsec --locked --example tx_mixed_projection -- \
  verification/tx-mixed-projection/*.conf > verification/tx-mixed-projection/after.out
python3 verification/tx-mixed-projection/compare.py
cargo test -p modsec --locked --test label_semantics tx_mixed_projection
```

Versions and native release-archive hash are allowlisted in `versions.txt`; the
native runtime version is in each raw output. Both public clients are retained.
`compare.py` normalizes only Rust Option syntax and message quoting; no fruit,
rule identity or ordering normalization. It asserts admission, full callback and
retained message/data streams, and successful continuation with no native
intervention. No historical/private test artifacts were used.

## Quality and indirect scope

Two new grouped regressions pass; the two existing #1221 regressions also pass.
Exact-head locked clean-checkout build, affected normal/boundary/error tests
(including §2.1), nightly format and all-target Clippy are tracked separately in
PR job evidence, not implied by this development result.

No direct FFI/unsafe, ABI, ownership-contract or dependency changes. Newly
admitted values and ordinary downstream TX writes can reach the existing
compiled consumer boundary. Indirect §6.4 inventory remains
`modsec::detector::{detect_sqli,detect_xss,modsec_detect_sqli,modsec_detect_xss}`;
Driver notified for independent assessment. No detector behavior is tested or
claimed here; ordinary QA and review are not Safety evidence. Mainline interaction #1235 was integrated from
`c36e0e3a7d6680c9916d214c05e79e151212fe69`: its case-insensitive TX
pattern matching and first-insertion display spelling are consumed by this
mixed projection. The only textual conflict was adjacent test-module
registration; both modules were retained. Four added ordinary fruit variants
(`upper-pattern`, `stored-spelling`, `sensitive-miss`, `sensitive-hit`)
separately retain admission, projected names/value/order and downstream echo
assertions, including explicit case-sensitive groups. All thirteen native
fixtures were freshly executed after integration, not inferred from old outputs.
No production adjustment beyond importing main was needed for these variants.
Independent combined-behavior reassessment is still required. T2536-002 is implemented pending independent
integrated confirmation, not closed. Unrelated T2518-002 remains unchanged.
