# T2809: sequential host attachment and 311 original REG pairs

Author measurements, not independent review or acceptance. Measured implementation
revision: `0a1c81b1e6cbbc8f566abda5b7425314db16345e`; assigned base:
`44ccd12406e7d321eedbd58e27714ca4a108b81d`. The later evidence-only update changes no measured Rust or adapter code.
A prepublication boundary audit found that explicit `evaluate_logging` leaves its
processed flag open: the first new-API guard therefore admitted attachment too
late. A permanent failing regression was saved, then fixed by checking actual
later-phase call counters as well as processed flags (`40fcddf1684ad707acf69047490502cd4be53be0`). The final
checks and paired run below include that fix; before/after logs are retained. §2.2 remains unmet. No Gap is self-closed.

## Design / exact scope

Add the general safe `Transaction::attach_request_body` host API: after request
headers, before any request-body/later phase, one borrowed complete byte slice,
including present-empty and non-UTF8. Unlike the existing `set_request_body`, it
accepts an earlier header intervention or disabled engine. It does **not** change
mode, clear intervention, parse bytes, run rules or apply limits. Failed execution,
duplicate input and late attachment remain errors. The legacy setter and segment
helpers retain their original restrictions. The REG-only host client attaches at
the original phase boundary, never early to conceal the API limitation. Response
attachment, host feedback and the four-column protocol remain unchanged.

Extend the explicit functional selection from 79 to 108 files and its bounded
admission grammar: ordinary update actions/targets, drop/host-only redirects,
JSON/form processor controls, JSON depth/argument/no-files limits, component/webapp
metadata, ordinary host variables, timers and byte-range validation. Updates are
checked against the same action/variable allowlists; the original directive is
transported unchanged, even when Rust rejects it. Admission is not a general
SecLang sandbox. No includes, hooks, file operators, persistence, audit destinations,
remote rules, XML processors, multipart processors, environment macros, arbitrary
resources or traffic. A redirect is returned as data; no URL is contacted.
Unselected or excluded records remain individually present, not silently skipped.

RegObservations/T2812 owns assertion-channel changes and effective-message
classification. Those parallel changes are **not** included in this measurement;
current bounded Rust diagnostics and missing error/audit rendering remain held.
Modes/T2803 confirmed its phase-two policy changes do not overlap host attachment.
No source modification or native instrumentation was used. All 198 installed REG
source JSON files were byte-compared with the pinned pristine Appendix A archive.

## Results and preservation

- **780 original IDs**, original input/metadata/expected objects, source hashes,
  ordered duplicate headers and numeric HTTP-version source tokens preserved.
  `preservation.py` reproduces the audit, including one positive and three
  deliberate-corruption controls. Selected source bytes also match originals.
- **311 actual pairs**: all previous 243 retained, **68 additional originals**.
  Exact additions and previous ten incomplete host IDs are in `preservation.json`.
  All ten now complete five Rust phases; there are **zero** process, framing,
  predicate or stage-execution faults in this run.
- Native original assertions: **309 passed / 2 held**. The held cases are
  `actions.json#2/#3`: `redirect_url` metadata has no mapping in this revision;
  actual redirect bytes remain in native stage observations. T2812 was notified.
- Rust original assertions: **45 passed / 51 failed / 215 held**.
- Explicit original checks: native **557 passed / 9 not reached / 2 held**;
  Rust **260 passed / 11 failed / 215 held / 82 not reached**.
- Upstream-default checks, separate from explicit expectations: native
  **962 passed / 27 not reached**; Rust **833 passed / 40 failed / 116 not reached**.
- **262** pairs load and complete both sides. Interventions/final status agree in
  **260**, differ in two. Ordinary message projections: **213 equal / 7 different /
  42 held** for disruptive classification. Nine pairs reject on both sides;
  **40** native-accepted records are Rust-rejected. Equal load rejection does not
  adjudicate rejection-reason equivalence.
- **469 originals unexecuted**: 388 unselected, 45 multipart restrictions,
  23 action restrictions, ten rule restrictions and three resource conditions.
  `residuals.json` preserves every held ID and separately computes admission causes
  even for unselected records: 169 multipart, 81 resources, 65 actions, 59 rules,
  37 version conditions, 36 operators, five variables, 17 grammar-admitted but not
  selected. Grammar admission is not an independent benignness or completion claim.

Exit **1** is expected from real scored assertion failures, not a tool fault.
Full original streams, exact frames, predicates/subjects, per-side actuals and
not-reached branches remain in the archive. No expected object was rewritten.
No internal-only assertion was established or waived. Native integer returns are
not falsely equated with Rust typed outcomes. Complete log semantics, captures,
collections, missing message metadata and separate connection/URI returns remain
outside the comparison. Timer/ID/debug nondeterminism stays raw; no full-stream
or timer-value equality is claimed. This is partial execution, not compatibility.

## Open roots / permanent reproduction

`verification/gaps/REG-ORIGINAL-SLICE-003.json` retains every observed load,
status/message discrepancy and its original source-bound evidence. New distinct
open roots: update-by-ID exclusion applied to `ARGS_NAMES` (native 200/Rust 403),
unsupported update `allow`, `pass`, `redirect`, ordinary absolute redirect,
`drop`, and message/tag ARGS exclusions. Absolute redirect cross-references
`REDIRECT-HOST-001`; it does not overwrite the existing local-redirect scope.
The pre-existing runtime target-by-tag 200/403 difference remains open. Other
pre-existing roots are retained, not regrouped merely by similar error text.

Nine safe minimized cases in `minimized.json` were separately executed through
both public clients, preserving raw frames/results in `minimized-evidence.tar.gz`.
They reproduce host continuation and each new open root. They are synthetic
reductions, **not** original counts or modified official records/expectations.
Their generic HTTP expectations remain scored even where the native status differs;
results, not a synthetic pass count, establish reproduction. The new permanent
`request_body_contracts::host_attachment` regressions cover continuation, absence
until attachment, byte identity, phase-two use, present-empty, duplicates and late
errors. Existing strict-setter regressions still pass. `REG-HOST-ATTACHMENT-001`
receives author follow-up evidence but remains open pending independent retest.

## Reproduction / provenance

```sh
git checkout 0a1c81b1e6cbbc8f566abda5b7425314db16345e
cargo build -p modsec-reference-regression-replay --locked
python3 verification/modsecurity-regression/paired.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression \
  --selection verification/modsecurity-regression/local-functional-files.json \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/T2809-rerun
# Expected exit 1: inspect per-side results and assertions.
```

For reductions, place the committed `minimized.json` alone in a new scratch root
and substitute `--execute-file minimized.json` for `--selection`. For preservation,
on the PR evidence revision run `python3 verification/modsecurity-regression/evidence/T2809/preservation.py`.
All runs require the Appendix A offline image. `manifest.json` retains full SHA,
archive/lock/client/source hashes, pristine runtime `whoAmI`, dynamic linkage,
compiler versions/configuration, exact commands and allowlisted environment.
The original source archive SHA is
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Binaries are excluded from the evidence archives; client sources and build commands
are included. Archive SHA-256:

- `paired-evidence.tar.gz`: `ac940713b1166198d296194799d5459c06a7ef1a05bb70419a356d8028928fae`
- `clean-build.tar.gz`: `fd9fc6a2e39e0ec79e8883351ceb75d4d495dc7daa58312ea7d33076ec3f9b35`
- `minimized-evidence.tar.gz`: `e9defd8c771985c4f8090ca0227860d3fea3782728e99c21b2cdbda693699ad6`

## Checks, individually tracked

Job `job-0000000000004857` at the measured revision archives all check logs. A
separate clean=true container `0ae253ae-74dd-477e-8d16-c16d6d508481`, no preheat or
shared sccache, imported the exact Git revision and passed the locked affected
build. An initial oversized combined scratch check timed out; its unavailable
check results are not relied on. The archived rerun resolved that evidence gap.
Inherited Cargo flags and warmed workspace target were preserved.

| Check | Command / result |
|---|---|
| clean locked affected build | `cargo build -p modsec-reference-regression-replay --locked`: passed |
| engine library | `cargo test -p modsec --lib --locked`: 329 passed |
| request/body regressions | `cargo test -p modsec --test request_body_contracts --locked`: 58 passed |
| host client | `cargo test -p modsec-reference-regression-replay --locked`: 7 passed |
| new API Rustdoc | `cargo test -p modsec --doc attach_request_body --locked`: 1 intended test passed |
| REG controls | `python3 -m unittest discover -s verification/modsecurity-regression -p 'test_*.py'`: 43 passed |
| legacy adapter | `python3 -m unittest discover -s verification/reference-regression -p test_rust_batch.py`: 57 passed |
| §2.1 example | `cargo run -p modsec --example three_transactions --locked`: GET Continue / POST 403 / GET Continue |
| formatting | `cargo +nightly fmt --all -- --check`: passed |
| affected all-target Clippy | `cargo clippy -p modsec -p modsec-reference-regression-replay --all-targets --locked -- -D warnings`: passed |
| native client | manifest's new `g++ -std=c++17 -Wall -Wextra -Werror` build: passed |
| original execution | 311 original pairs; expected exit 1 from scored differences, no tool faults |

No duplicate workspace run or final acceptance/coverage-percentage claim.

## §6.2 and §6.4 complete affected inventory

No added/upgraded direct, transitive, build or development dependency; no lockfile
change. Existing Rust and verification-only installed native dependencies,
versions, licenses, source provenance and lifecycle contracts are unchanged.
Production still never links libmodsecurity; the verifier alone uses it.

Direct production addition: `modsec::Transaction::attach_request_body`, entirely
safe Rust. Its calls to `modsec::Request::with_request_body` and
`modsec::Transaction::observe_host_state` are existing safe borrowing/observer
operations; the latter catches observer unwinding as before. No transaction field,
resource layout, ownership representation, destruction, concurrency or trait
invariant changed. Bodies of arbitrary bytes in these same inactive/intervened
states were already representable by the safe construction-time Request API.
Only attachment time is newly supported. Subsequent parser/operator/transform FFI
paths still receive the same valid borrowed byte-slice domain and unchanged
resources/contracts, and are not altered by this method or adapter admission.

Added/modified/indirectly invariant-affected project-authored `unsafe fn`/method:
**none**. Safe entry point containing unsafe: **none**. `unsafe impl`, including
Send/Sync: **none**. Rust FFI wrapper or safety contract affected: **none**. The
changed Rust client calls the new safe host API. The unchanged standalone C++
client calls pristine public C++ APIs, not a Rust FFI wrapper. Additional native
execution is bounded by admission and does not change any native source. No object
requiring a new dedicated Safety or second FFI review was identified; this is an
affected-scope inventory, not a safety proof.
