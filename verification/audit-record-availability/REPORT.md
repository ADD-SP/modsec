# T-2907 — configured Native record availability

Author evidence only. REG-ACTUAL-AUDIT-RECORD-004 remains open; §2.2 NOT met.
Initial checkout `72a6711b58d7353cdafdbf7d7ab3dac61b101c69` includes #1399 and
#1401. Integrated base refreshed/merged at `e004aee19701ef9de863d23c588474fc4e8ffa43`.
Coordinated concrete shared replay/lib paths with #1406; ordinary server text and
source-aware replay changes belong there and are not replaced here. JSON missing
fact delivery is disjoint T-2916; evaluation/default action ordering is T-2915.

## Design and root causes

All six originals (`auditlog.json#5-9`, `issue-2000.json#1`) issue header-stage
interventions. Both `serialize_audit_serial` and its shared text validation rejected
`request_headers_intervened` before inspecting selected, finalized facts. Thus
configured delivery returned `UnavailableRecord` despite valid selected audit
messages. This was a production eligibility exclusion, not missing connection
facts, a writer-init fault or adapter assertion failure. Remove that exclusion
only for Native Serial (and its shared validation). Failed processing and absent
selection remain unavailable. Legacy text/JSON eligibility is unchanged.

Unmasking the records exposed a separate F discrepancy: Native emits its request
HTTP version, not the `processResponseHeaders` protocol argument. Native Serial
now uses supplied request protocol and no longer requires an unused response
protocol. Missing required request protocol/status/headers stay typed errors.
Corrected local Rust regressions that had explicitly preserved the wrong Serial
protocol; original upstream inputs and expectations are untouched. Native public
source `transaction.cc` B/F serialization and the pristine public-API controls
`native.cpp` corroborate this; no oracle instrumentation.

The REG host delivered raw request version tokens through a protocol field used
verbatim by audit B/F. It now supplies `HTTP/<token>` in REG host mode only,
faithfully modeling native processURI. Explicit empty is `HTTP/`, not absent;
missing stays missing. General replay mode is unchanged. No invented response,
identity, connection, body bytes or expected-message text is supplied.

The existing bounded H renderer may omit unsupported explanations/reference and
source provenance. These are outstanding, not supported/compatible credit.
Ordinary server text is independent and is not fabricated from audit output.

## Permanent measurements

`before-and-controls.tar.gz` retains the initial integrated-main original pairs,
actual file observations, raw frames, unchanged original inputs, manifests/hashes,
intermediate engine-only rerun, public native controls and development logs.
Baseline: native eight original audit predicates pass; Rust two pass, six fail
with actual existing empty files and typed `ConfiguredAudit(UnavailableRecord)`.
Intermediate engine-only repair: six become nonempty and predicates pass, but
protocol and H differences remain; this is not full compatibility.

The native controls use request versions `1.0`/empty, response protocol `HTTP/2`,
normal/header-denied transactions and actual local Serial files. All four assert
observed F request protocol/status/header bytes and presence of H/denied rule ID.
Inputs are benign local synthetic data; no network, hooks, credentials, upstream
edits or instrumentation. Exit 1 is a failed known answer, 2 a client/setup error.

```sh
export CARGO_NET_OFFLINE=true
g++ -std=c++17 -Wall -Wextra -Werror verification/audit-record-availability/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/T2907-native
root=$(mktemp -d /tmp/T2907-native.XXXXXX)
/tmp/T2907-native "$root"
cargo test -p modsec --test audit_harness --locked
cargo test -p modsec --lib configured_tests --locked
cargo test -p modsec-reference-regression-replay --locked
cargo build -p modsec-reference-regression-replay --locked
python3 verification/modsecurity-regression/paired.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression --ordinary-audit \
  --rust /workspace/target/debug/modsec-reference-regression-replay \
  --output /tmp/T2907-pairs # output must not exist
```

### Clean locked affected build

At `d41525360efaa86961cde946115cb017e4b915d3`, a `clean=true` scratch
container (no preheat/shared sccache) passed
`CARGO_NET_OFFLINE=true cargo build -p modsec -p modsec-reference-regression-replay --locked`.
The initial offline attempt failed because its empty Cargo cache lacked
`json-event-parser`; copying the existing local registry cache, without changing
Cargo.lock or contacting a registry, resolved that environment failure. Build
output and tool versions are under `checks/`. Inherited target warning flags were
not overridden; no production dependency was added or upgraded.

Re-executed native known answers: four cases pass (normal/denied × `1.0`/empty),
actual record sizes 223/217/593/587 bytes. Missing argument and nonexistent-root
fault controls each return 2, distinct from known-answer failure 1. The final checks and paired measurements follow.

## §6 scope and limits

No dependency/lockfile change (§6.2 no newly introduced direct/transitive versions).
No added/modified unsafe, FFI contract or unsafe impl. Direct production changes
are safe Transaction serialization guards and F field selection. Indirectly
reachable existing safe serialization/configured writer methods now accept a
previously excluded finalized transaction state; independent Safety must assess
per-object scope including existing clock/identity/store dependencies. Existing
operator FFI entry conditions are unchanged. No self-approval/merge or safety
proof. Regression matrix covers private-root Serial/Concurrent writes,
idempotency, missing connection facts, prior-failure retention and unchanged
selection/controls. Ordinary public serializer regressions retain boundary,
missing-fact/error and legacy exclusion coverage.

## Final author checks and original rerun

`checks/final-checks.tar.gz` preserves commands, configuration/tool versions and
individual outputs from job `job-0000000000005046` at
`d41525360efaa86961cde946115cb017e4b915d3` (same production/test source as final head):

| Check (all Cargo commands locked, offline, inherited flags) | Outcome |
|---|---|
| `cargo test -p modsec --test audit_harness --locked` | 86 passed |
| `cargo test -p modsec --lib configured_tests --locked` | 13 passed |
| `cargo test -p modsec-reference-regression-replay --locked` | 12 passed |
| `cargo build --workspace --locked` | passed |
| `cargo test --workspace --locked` (including §2.1) | passed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | passed |
| `cargo +nightly fmt --all -- --check` | passed |
| `python3 -m unittest discover -s verification/modsecurity-regression -p 'test_*.py'` | 67 passed |
| `cargo llvm-cov -p modsec --test audit_harness --locked --summary-only` | passed; 30.55% total lines for this scoped suite |

Coverage is a scoped measurement, not final-acceptance coverage. No low-coverage
code was excluded. The first paired command in that archive did not execute:
the log wrapper treated a slash in `paired.py` as a missing log subdirectory.
This is an environment/harness failure, not a failed engine measurement.

Corrected paired execution job `job-0000000000005051` passed at
`5704c1c1de6cb5f644912950738d14032ff9d523`. `final-pairs.tar.gz` preserves
its build output, all original inputs/hashes, raw frames, actual file bytes,
errors, isolation and versions. `final-summary.json` indexes the eight selected
originals; other inventory rows remain explicitly held/not run. Seven selected
cases have nonempty actual files on both sides; `issue-2196.json#1` retains an
existing empty file on both sides. All eight original audit predicates pass on
both sides. The six formerly unavailable cases now produce records without
serializer errors. The `action-ctl_audit_engine.json#1` control still reports
`UnsupportedSection(C)` from the separate public serializer candidate; its actual
configured file is present, nonempty and passes its predicate. These observations
must not be conflated.

Complete audit semantics remain held: H explanations, reference and source
provenance differ; nondeterministic identifiers/timestamps are retained raw, not
claimed equal. Server rendered text remains unavailable on this branch pending
#1406. No full compatibility, §2.2 completion, independent verification or Gap
closure is claimed. This PR repairs configured record availability and the
measured protocol projection only.

## Integrated composition recheck

Merged main `c796b2d5439975be9dea8c5e321856ba6953ab2b` (including #1410)
into task revision `831f1db4061919054398053133f02841fef6a4c9`.
`checks/integrated-composition.tar.gz` preserves job `job-0000000000005072`:
locked offline workspace build, workspace tests (including message logging),
explicit §2.1 `phase1` tests, all-target Clippy `-D warnings`, nightly formatting,
and Python 67 tests all pass. Tool versions and individual commands/logs are
archived. The eight unchanged ordinary originals were actually rerun against
pristine v3.0.17 and this integrated Rust revision. `composition-summary.json`
indexes all eight passing audit predicates, actual file sizes, and the separate
retained `UnsupportedSection(C)` candidate error. Seven nonempty paired files
and the paired empty-file control remain; no full semantics credit is claimed.

Preceding job `job-0000000000005068` passed audit86/configured13/replay12,
then failed to select the obsolete `phase_diagnostics` target (now consolidated
under `message_logging`), before broad checks. Its logs are artifact
`f06ea7c8-aec3-4046-9685-82cf261730e6`; the corrected job above covers the
actual workspace tests. This command-selection failure is not a product failure.
No production source or test assertions were changed during composition.
The Gap and all previously stated semantic exclusions remain open.

## Current-main recheck (#1411 included)

Merged main `5cf41ea36c70c20f1af4de2e80ce788845ff7aed` into measured revision
`54ed8ef6b813fe0d6dce1c170501e1a91882447c`. Job
`job-0000000000005080` passed affected audit86/configured13/replay12,
explicit §2.1 phase1, locked offline workspace build/tests, all-target Clippy
`-D warnings`, nightly formatting and Python67. Commands, versions, configuration
and individual outputs are in `checks/current-main.tar.gz` (artifact
`e3f26cd2-6283-4ccf-a321-a39801f88558`). Pristine v3.0.17 and the integrated
Rust engine actually reran the eight screened unchanged originals; all eight
original predicates pass on each side. `current-main-summary.json` separately
indexes actual configured files and candidate serializer errors. Seven nonempty
paired files and the paired empty-file control persist; the separate
`UnsupportedSection(C)` error persists. No source/test changes were needed.
Previously stated H/provenance/server-renderer exclusions and open Gap remain;
this is author evidence, not independent verification or full compatibility.
