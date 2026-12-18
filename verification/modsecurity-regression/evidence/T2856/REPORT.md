# T2856: bounded follow-up of incomplete Rust REG executions

Author evidence, not independent review or acceptance. This is a partial scoped
delivery: all 36 historical incomplete records are mapped, but only 16 manually
admitted benign originals are reexecuted. **§2.2 is not met; no Gap is closed.**

## Fixed versions and evidence

- Fixed production main: `76eb179f4bd72b3ab0df65c68835918d9baace9c`.
- Measured final verifier: `cfe384acf63987f805bd5974eee6d8e0226430db`.
- Exact measured source tree: `423bb0cd96fb211afac4dd98acc56011704a6bff`.
- Later commits add only documentation/evidence, not measured code.
- No production source, Cargo dependency/lockfile, Rust unsafe object or FFI
  contract changed. Native observations use installed public reference headers;
  the reference library/source is unmodified. There is no oracle instrumentation.
- Artifact `077b09e3-ad28-4769-a84f-1919407cd7fb`,
  `T2856-benign-incomplete-pairs-and-checks`, 746600 bytes,
  SHA-256 `aa6cebe6fba85fdf4d4488e30a7ad1317e39e5d5a2dca46876d8d3fc4a914a06`.

The artifact contains `T2856-final/` (780 original inputs/expectations indexed,
16 actual pairs, raw frames/stdout/stderr, sources, hashes, isolation commands,
file effects, build/runtime versions), `T2856-paired/` (earlier diagnostic run
before the UTC environment correction; **not reliable clock compatibility
evidence**) and `T2856-checks/` (separate commands/logs). The Git
`incomplete-cases.jsonl` maps each of the 36 IDs to historical and new evidence
lines. `checks.json` binds command, revision, configuration, scope and outcome.
Historical T2843 raw artifact retrieval initially returned `artifact unavailable`.
After Driver granted access, only `T2843-paired/results.jsonl` was read as data
from the archive (no extraction/execution of archive programs). Every historical
error diagnostic, attempted/completed/skipped mapping and original source hash
was then linked in the 36-case index. The old protocol did not transport enum
identity: display-only diagnoses are retained without inventing typed causes.
The prior report is not overwritten.

## Results and explicit limits

16/36 selected originals have new faithful paired attempts. Native original
assertion aggregates: 16 passed. Rust: 8 held on real typed phase errors, 8 failed
original debug predicates after completing every phase. No harness fault was
reported. Eight TIME-family phase failures disappear after correcting the jail;
the eight remaining engine failures are now typed, source-indexed observations,
not merely missing output. Their later phases/terminal assertions remain held.
The earlier all-held selected run incorrectly exited 0; the runner now exits 1
for held executed assertions/incomplete execution. The final paired run exits 1.

20/36 originals are **not reexecuted**: outside the manually admitted benign
follow-up, including regex-limit, malformed-body/XML/protocol-related inputs and
cases not reassessed for this scope. Their original inputs/assertions are retained;
there are no invented current outcomes. Four external-resource originals remain
held (`config-secremoterules.json#1/#2/#3`,
`operator-ipMatchFromFile.json#3`) without substitutions or fixture traffic.
Across the full 780 index: 760 held as unselected, 4 external holds, 16 actual pairs.
No script/hook or adversarial original was executed. Native/Rust start from the
same disposable chroot, uid 65534, with sockets denied. Synthetic cookie labels in
selected originals are test fixture bytes, not actual credentials.

## Confirmed tool root and open production roots

1. **UTC environment (8 TIME originals):** `IsolatedRunner.run` sets `TZ=UTC`,
   but the jail formerly lacked `/usr/share/zoneinfo/UTC`. Public Rust
   `clock::process_timezone` resolves named zones there and returned
   `VariableResolution(LocalTime(InvalidTimeZone("UTC")))`. Supply the actual
   identical TZif bytes to both clients and record their hash. An isolated
   present/absent KAT distinguishes successful execution from the exact typed
   error. This was a harness/environment fault, not a confirmed engine defect.
2. **RESOURCE key macro admission (3 originals):** `action-setrsc.json#1`,
   `collection-resource.json#1/#2` return `TransactionError::State` with
   `InvalidMacro("REQUEST_COOKIES:PHPSESSID")` or `InvalidMacro("ARGS.resource")`.
   `state::TransactionState::expand_resource_key` (state.rs:884 onward) validates
   only TX-dot and REQUEST_HEADERS macro families before substitution;
   `evaluate.rs` InitResource/SetResourceKey uses it. Native completes unchanged
   originals. This shared guard is a concrete production repair target.
3. **SESSION assignment routing (2):** `action-skip.json#1/#3` return
   `State(InvalidName("SESSION.score"))`. The surviving SESSION write reaches
   TX-oriented assignment-name validation rather than supported SESSION handling
   (`evaluate.rs` setvar dispatch; `state.rs` normalize_assignment_name).
4. **Expanded TX destination validation (1):** `collection-tx-with-macro.json#2`
   returns `State(InvalidName(...))` for the expanded destination containing
   fixture cookie punctuation and a literal trailing `%`. Expansion reaches
   `state.rs::apply_setvar_bytes_impl`, but normalize_rule_name_unprefixed rejects
   that expanded spelling. Preserve this original; do not sanitize its input.
5. **Bare GLOBAL setvar (1):** `issue-1831.json#3` returns
   `State(InvalidSetVar("setvar:global.alerted_970018_iisDefLoc"))`.
   GLOBAL dispatch in evaluate.rs requires an equals separator (around line 5707),
   unlike the native original's accepted implicit assignment form.
6. **IP assignment RHS context (1):** `variable-RULE.json#7` returns
   `State(InvalidMacro("RULE.msg"))`. The IP assignment path uses a bounded macro
   expansion context rather than the ordinary rule RHS context that exposes
   current RULE.msg (evaluate.rs IP setvar branches; state.rs expansion helpers).
   Native completes. Further variants belong to the production repair task.

The last five items identify narrow source mechanisms and observed errors, not
proof that every related semantic differs for every input. Production repairs
were reported to Driver for separate work; this PR does not change production.

## Read-only historical diagnosis of the other 20 records

The now-accessible original archive confirms actual error records, not a silent
absence of all Rust outcomes. Their **later continuation** remains unobserved;
there is still no new execution on the fixed current main for these 20. Grouping
below is by recorded diagnostic family, **not** an independently revalidated
current production root or a type recovered by parsing prose:

- Four TX expanded-name punctuation rejections: `issue-1943.json#2`,
  `issue-960.json#2/#3`, `rule-920274.json#1`.
- One TX selector-name rejection: `issue-2296.json#6` records
  `invalid TX variable name /esTrictEd_headers/`.
- Four PCRE match-limit error records: `operator-rx.json#4/#5/#6`,
  `operator-rxGlobal.json#2`.
- Four dynamic PCRE compile-error records: `operator-rx.json#8/#9`,
  `operator-rxGlobal.json#4/#5`.
- Five macro error records for `MULTIPART_BOUNDARY_WHITESPACE`:
  `variable-MULTIPART_STRICT_ERROR.json#11` through `#15`.
- Two lifecycle prior-failure markers: `variable-XML.json#3/#7` record
  `request-header execution previously failed` at attempted request_body.
  The first causal failure is not established by that marker; do not equate it
  with an independently observed request-header error return.

All original metadata/expectations and each actual completed-stage prefix remain
accessible by archive/line. These records were **read, not rerun**. This is not an
exception to the prohibition on executing excluded/adversarial inputs. Production
repair owners can use new ordinary synthetic fixtures to establish root causes.

## Observation fidelity and remaining work

Variant names come from exhaustive matching of the public Rust error enum, not
Display-text classification. Nested Debug causes, original diagnostics, completed
outcomes and skipped phases are retained. Old untyped errors stay untyped.
An API error is not an HTTP denial or a loader rejection.

New native/Rust phase snapshots compare ordered retained rule IDs and numeric
severity, version, revision, accuracy and maturity. Present-empty differs from
missing. Text/tags use the separate existing comparison; snapshot phase and
ordered records preserve associations rather than rule-ID-only deduplication.
A genuine nonempty public metadata KAT matches both clients; deliberately changed
severity differs, missing snapshots hold, malformed frames fail closed.

Audit availability/errors and Rust structured deliveries are retained explicitly;
missing audit streams no longer have `raw_equal=true`. They do **not** establish
audit semantics or a native-compatible Rust server-error renderer. TX assignment
events remain retained Rust-only observations; full native collection enumeration
requires a contract beyond the installed public headers (KeyExclusions is only
forward-declared there). We did not add private reference headers, fabricate
values from rules/expectations, or normalize away failures. Persistent collections,
full captures, expiration, server rendering and audit normalization remain held.
No random-validation or full-suite compatibility result follows from this work.

## Checks and reproduction

Affected targets were tested first. Nine Rust tests cover ordinary acceptance/
denial, isolation, boundary/truncated frames and a real typed phase error. Python
suites run 63 adapter/KAT tests and 58 shared-bridge regressions. Build, tests,
Clippy and formatter are separate records in `checks.json`. The unchanged §2.1
public API example retains its valid result on identical production source:
GET continues, POST denies 403, following GET continues. No workspace test rerun
was required for this verifier-only change. Coverage was not measured; no final
coverage/unsafe acceptance claim is made.

Clean locked build: scratch container `clean=true`, no preheat/shared sccache,
exact source tree above, empty isolated target, local dependency cache:
`CARGO_TARGET_DIR=/tmp/T2856-final-clean cargo build -p modsec-reference-regression-replay --locked --offline`.
It passed. The directory override is confined to the required clean scratch
check; the warmed workspace target was preserved. **Operational limitation:** an
earlier scratch build omitted `--offline` and Cargo fetched locked registry
packages/index. This was disclosed to Driver; it is not an offline result and
not fixture traffic. Subsequent clean build and fixture runs use offline Cargo.
No dependencies changed and no further registry access was needed.

```sh
cargo build -p modsec-reference-regression-replay --locked --offline
CARGO_NET_OFFLINE=true python3 verification/modsecurity-regression/paired.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression --benign-incomplete \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/T2856-reproduce
# Expected exit 1; failures/holds are not waived.
CARGO_NET_OFFLINE=true cargo test -p modsec-reference-regression-replay --locked
CARGO_NET_OFFLINE=true python3 -m unittest discover -s verification/modsecurity-regression -p 'test_*.py'
CARGO_NET_OFFLINE=true python3 -m unittest discover -s verification/reference-regression -p test_rust_batch.py
cargo +nightly fmt --all -- --check
CARGO_NET_OFFLINE=true cargo clippy -p modsec-reference-regression-replay --all-targets --locked -- -D warnings
```

User instructions: [English](../../INCOMPLETE.md), [Chinese](../../INCOMPLETE.zh-CN.md).
Independent review/reexecution remains required. No self-approval or merge.
