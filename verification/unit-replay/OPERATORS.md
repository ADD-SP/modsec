# UNIT operator residual slice (T-2761)

## Scope and design

Verification only; no production engine, dependencies, official inputs or
expectations change. The boolean component dispatcher is isolated in
`src/operators.rs`. Python now admits the existing `rxGlobal` and `noMatch`
public component routes (24 historical rows). Expected values never enter Rust.
`operator_slice.py` authenticates original source bytes and zero-based ordinals
through the existing snapshot binding, accounts for all 122 historical
unsupported rows plus four parameter-error rows, and executes only 25 explicitly
reviewed ordinary examples. Other rows are **held**, not passed or compatible.
The full unrestricted official suite is not executed by this change.

```sh
python3 verification/unit-replay/build_source_snapshot.py \
  /opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests /tmp/sources.json
python3 verification/unit-replay/operator_slice.py --source-snapshot /tmp/sources.json \
  --execute-ordinary --output /tmp/operators.jsonl
python3 -m unittest discover -s verification/unit-replay -p test_operator_slice.py -v
python3 -m unittest discover -s verification/unit-replay -p test_replay.py -v
cargo test --locked -p modsec-unit-replay
cargo run --locked -p modsec --example three_transactions
cargo +nightly fmt --all -- --check
cargo clippy --locked -p modsec-unit-replay --all-targets -- -D warnings
```

Without `--execute-ordinary`, every row is held and no worker starts. Execution
produces 21 ordinary boolean observations (18 `rxGlobal`, three `noMatch`) plus
one `ipMatch` component observation following unsuccessful initialization.
All 22 match their unchanged boolean fixture expectations. Global capture-group
and capture-action assertions are separately held: a boolean pass is not a
complete fixture pass. Three other `rxGlobal` cases are deliberately unexecuted
under the ordinary-only scope. No native reference execution or compatibility
claim is made. A synthetic wrong expectation remains a failing regression
control in the self-tests, rather than being rewritten to match the worker.

## Remaining capabilities

| Rows | Classification | Concrete next capability |
| ---: | --- | --- |
| 69 `verifyCC`, 5 `verifyssn`, 4 `verifysvnr`, 3 `verifycpf`, 5 `geoLookup` | Engine functionality missing (86 rows) | Compile/evaluate these operators; no implementation is present in `compile.rs` operator dispatch. |
| 6 `pmFromFile` | Harness context missing | Bind original fixture resource initialization, file lookup and receipts to `PhraseMatcher::from_file*`, not `pm` tokenization. |
| 3 `detectSQLi`, 3 `detectXSS` | Harness component access missing | Engine/transaction support exists, but detector helpers are private. Transaction replay is not a substitute for all UNIT component/override semantics. No detector execution here. |
| 3 `rxGlobal` | Execution held | Outside the reviewed ordinary slice; never counted as executed. |
| 3 `validateByteRange` | Public strict initialization rejected; UNIT evaluation held | Public component initialization result plus retained state is missing. `ByteRange::compile_component` is private; do not fabricate a matcher after failure. |

## Four parameter errors and source decoding

Exact unchanged cases are in the authenticated 126-row raw ledger, including
source SHA-256 and original ordinal. `test/unit/unit.cc` calls `op->init` but does
not branch on its boolean result before evaluation. Therefore a failed strict
public parse is **not** a UNIT boolean observation. `ipMatch.json#16` can now use
existing feature-gated `IpMatch::initialize_component`: initialization is false,
evaluation is false, and the boolean fixture assertion passes. Production
`IpMatch::parse` and rule admission remain strict (covered by existing tests).
`validateByteRange.json#1` (empty parameter), `#2` (`xxx`) and `#3` (`xxx`) still
return the real strict public error; no UNIT evaluation is fabricated.

`unit_test.cc` assigns `YAJL_GET_STRING` to a C-string constructor before calling
`json2bin` for **input**, not parameter. Consequently a JSON NUL truncates the
string first; literal backslash-x00 becomes a byte only afterward. In particular,
`validateByteRange.json#3` contains a JSON NUL, so its effective input is empty,
not byte `00`. This PR corrects that verification conversion and adds controls
for both cases. Parameters retain backslash text. Malformed escape tokens remain
unavailable, not guessed. This slice does not establish the decoder for every
possible recursively introduced escape sequence.

The historical five UTF-8 mismatches in `VERIF-UTF8-FIXTURE-001` came from an old
literal-text decoder and cannot establish engine differences. The separate
`utf8-provenance.json` pins the five unchanged source cases and current effective
bytes, including the literal backslash-zero text that `json2bin` does not replace.
They are not rerun here; the gap remains open pending independent evidence.
The archive-authenticated `unit.cc` and `unit_test.cc` are preserved with evidence;
no reference behavior is guessed and no native comparison is claimed.

## Safety and exclusions

No unsafe code, FFI wrapper, dependency or production implementation changes.
Existing component calls are retained. Newly Python-reachable `rxGlobal` uses
`modsec::regex::Regex::{new,captures_iter}` through pcre2's indirect native
backend; Safety scope was reported to Driver for independent disposition.
`noMatch` is a safe `StringOperator` call. Existing IP component initialization
and parsing paths are unchanged. No transformation implementation is modified.
In particular, the separately reported `factory-transform-` prefix slicing issue
is outside this operator deliverable and is not evidence of transformation
correctness. Workspace-wide tests are not duplicated: only the affected binary,
its existing stage tests, Python harness tests and ordinary three-transaction
example are requested. Raw commands, tool versions, source identities, results,
clean-build details and limitations accompany the evidence artifact/PR.
