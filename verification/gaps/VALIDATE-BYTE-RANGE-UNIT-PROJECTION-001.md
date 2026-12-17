# validateByteRange unit projection versus public loading

Status: ordinals 1–3 now have a shared safe Rust component projection; independent
review/integrated verification pending. Ordinal 7 is outside this increment.

Discovery SHA: `217927245ae66c93b5797358020c6fd7e56e106c` (the first
checkpoint recording this distinction and its source-bound observations).

## Source-bound records

Source: `/opt/modsecurity-v3.0.17.tar.gz`, SHA-256
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`;
member `modsecurity-v3.0.17/test/test-cases/secrules-language-tests/operators/validateByteRange.json`.
Selected zero-based records only (preserved exactly):

* ordinal 3: `{"param":"xxx","input":"\u0000","type":"op","ret":0,"name":"validateByteRange"}`
* ordinal 7: `{"input":"Ð","param":"0-255","name":"validateByteRange","ret":0,"type":"op"}`

Reproduce selection: `tar -xOf /opt/modsecurity-v3.0.17.tar.gz modsecurity-v3.0.17/test/test-cases/secrules-language-tests/operators/validateByteRange.json | jq '.[3], .[7]'`.

## Evidence and interpretation

Environment: `pkg-config --modversion modsecurity` reports `3.0.17`.
With the unmodified installed public checker, a one-rule ordinary ruleset
using `@validateByteRange xxx` is rejected (`Not able to convert 'xxx' into a
number`); `@validateByteRange 0-255` loads one rule. Commands:
`modsec-rules-check /tmp/br3.conf` and `modsec-rules-check /tmp/br7.conf`.
The latter file contains `SecRuleEngine On` and a normal REQUEST_METHOD rule.
Rust public API tests independently verify the invalid parameter is rejected
as `ByteRangeError`, and the ordinary 0-255 ruleset loads and leaves the
fixture's `Ð` request method without intervention.

For ordinal 3, the upstream internal unit harness ignores failed operator
initialization and evaluates a zero-initialized table. The loader first truncates
the JSON NUL input to an empty std::string; that empty input explains false.
Its false boolean is
therefore an internal projection, not evidence that native rule admission or
construction succeeds. Public native and Rust loading both reject the malformed
parameter. Production remains strict; no invalid state is manufactured.
Source attribution: upstream v3.0.17 `test/unit/unit.cc`,
`OperatorTest::init` calls `op->init(t.filename, &error)` and returns the
operator without checking the initialization result; `perform_unit_test_once`
then evaluates it. The scoped ordinal-3 expectation is therefore attributable
to that harness flow, not a successful public ruleset load. The upstream test
source path and this explanation concern only this selected record; no other
fixture records were inspected.

For ordinal 7, preserve the official `ret:0` expectation, but do not treat it
as an admitted-rule result. Public ordinary ruleset admission succeeds on both
engines. The Rust test checks a normal execution; this record does not claim an
independently measured native public transaction result. Thus no general engine
change is justified by these records. Fixture-unit verdicts, public load
results, and observable execution are distinct layers; this evidence covers
admission and the stated Rust execution only.

Regression command: `cargo test -p modsec --test phase1 validate_byte_range --locked`
(2 selected tests pass). Rust version/configuration are those of the assigned
workspace; locked dependencies. Evidence is limited to these two selected
records and these ordinary public rules.

## T-2535: ordinary component ordinals 1–3

Implementation checkpoint: `e7e36a4a499c666868eb791780dd1e25d70027b7`;
base/discovery for this increment: `0f389ba454d4e71585332ee991936ebd42269c55`.
Additional T-2460 checkout was verified at
`38392fe18b763a7c1883e53fb76c4bb5adc96c1f`; its files are unchanged.
Public #1182 discussion was reviewed before design. Its admission distinction
is retained; the earlier false-result explanation above is made precise here.

Exact originals, standalone C++ component probe, raw paired output, source
hashes/excerpts, and reproduction command are in
[`component-ordinals-1-3/`](VALIDATE-BYTE-RANGE-UNIT-PROJECTION-001/component-ordinals-1-3/).
Only these three selected whole records were replayed, not a corpus driver:

| Zero-based ordinal | Parameter | Original input | Expected | Native/Rust initialization | Native/Rust actual | Assertion pair |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | empty | `TestCase` | 1 | failure/failure | 1/1 | pass/pass |
| 2 | `xxx` | `TestCase` | 1 | failure/failure | 1/1 | pass/pass |
| 3 | `xxx` | JSON `\u0000` | 0 | failure/failure | 0/0 | pass/pass |

The original `UnitTest::from_yajl_node` assigns `YAJL_GET_STRING` (a C string)
to `std::string`, then applies `json2bin`. Thus ordinal 3's effective input is
empty, **not** a one-byte NUL. No binary escape remains for `json2bin` to
replace in any selected record. Original input and expectation are preserved;
this is the original harness's input projection, not an engine input rewrite.
An empty membership table with nonempty input yields true, and with empty
input yields false. Results are computed by actual membership evaluation,
never inferred from initialization failure or substituted constants.

Native source review establishes that the constructor zeroes the full table;
`init` returns false before setting any bit for these parameters; `evaluate`
only reads the fully initialized table and appends offsets to a valid
`RuleMessage`. It neither requires successful initialization nor executes a
rule/transaction phase. The probe uses public `Operator::instantiate`, `init`,
and `evaluate`, with ordinary lifetime-valid empty ruleset/transaction/message
context (as the original UNIT harness does). No invalid rules are loaded or
executed, no private access, uninitialized state, instrumentation, external
traffic, or other original records. Runtime reports v3.0.17; relevant installed
source files byte-match the release archive. Optional components are not used.

Rust `ByteRange::parse` and the private UNIT test route both call the same
`compile_component`/`initialize` and unchanged `matches`. Initialization mutates
the zeroed component directly; its actual error is returned separately.
Production discards the component on error exactly as before. No public API,
rule acceptance, dependencies, Cargo.lock, FFI, or unsafe contracts change.
Direct/indirect §6.4 impact inventory: none; these functions use only safe
array/slice/integer operations and introduce no path to a project unsafe or
FFI object. Existing unrelated FFI paths are not exercised by this component.

Permanent tests are grouped in existing modsec lib target module
`validation::tests::ordinary_unit_range_components`, individually selectable.
They preserve all three originals, check typed initialization failure separately
from actual output and expected assertion, and ensure public `ByteRange::parse`
still rejects each parameter. A normal uppercase-range control verifies shared
production/UNIT evaluation, normal text outside the range, and empty boundary.
Existing malformed-range/error tests and public phase1 admission/§2.1 tests
remain intact. No blanket UNIT-adapter coverage or full §5.2 completion is claimed.

Reproduce from repository root:
`bash verification/gaps/VALIDATE-BYTE-RANGE-UNIT-PROJECTION-001/component-ordinals-1-3/reproduce.sh`.
Environment: rustc 1.100.1, Cargo 1.100.1, nightly rustfmt 1.12.0-nightly;
Linux x86_64; inherited target Rust flags `-D warnings`, sccache;
ModSecurity 3.0.17, YAJL 2.1.0, C++17, `/usr/local` shared library.
No new dependencies. Source archive SHA-256 is recorded above.

This repairs the missing component projection, not malformed-rule admission.
The broader gap stays open for independent verification and any remaining
scope. Raw check reports and exact-head check receipts are provided with the PR.
