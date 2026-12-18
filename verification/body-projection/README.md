# Body projection observations (T-2772)

## Design and scope

The SecLang scalar names `REQUEST_BODY` and `RESPONSE_BODY` already loaded on
baseline `379b3ee767946ed2289452350cab37f154405961`, individually and in a target
union. They were **not missing syntax support**. Both engines reject keyed body
selectors, including inside a union. Generic Rust transaction readback instead
returned `UnsupportedSelector` for both bare names. That is distinct from an
absent value, an empty scalar, or an empty collection. T2762's report artifact
`98d1115b-f415-4910-99ce-cb316826ce19` explicitly held those observations; it did
not establish native body-variable parity or identify a broken native getter.

This change publishes borrowed, unkeyed body scalars via `Transaction::readback`:
empty before the relevant body phase; then the inspected request or selected,
retained response snapshot. Original host attachments remain separate. Partial
processing exposes only the retained prefix; disabled/rejected processing exposes
empty. Keyed selectors still error. This is a Rust API design, not a claim that
native has an equivalent generic host getter.

Two measured semantic defects are corrected generally:

1. The response resolver returned no candidate before body publication. Native
   has an empty scalar: `@rx ^$` matches in phases 1–3, both individually and in
   `REQUEST_METHOD|RESPONSE_BODY`.
2. Late request snapshots fell back to the original attachment when access was
   disabled, or when phase two was skipped. Native keeps the request scalar
   empty in both conditions. Late snapshots now use the published decision, or
   empty when none exists. Neither buffering nor limit/processor production is
   changed. No evaluator/compiler edit was necessary.

`REQUEST-BODY-ACCESS-LIMIT-001` remains relevant: access Off must still enforce
Reject. The permanent regression keeps 403 and the original host attachment.
T2766 producer behavior is excluded. See the separate Reject-phase residual
below; no complete compatibility or independent-confirmation claim is made.

## Reproduction and evidence

In the prescribed offline image, from the repository root:

```sh
c++ -std=c++17 -Wall -Wextra -Werror verification/body-projection/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/body-native
cargo build --locked -p modsec --example body_projection_replay
python3 verification/body-projection/replay.py /tmp/body-results
cargo test --locked -p modsec --test request_body_contracts body_projection
```

`replay.py` records outputs and process status, not compatibility verdicts. It
raises on a nonzero client process exit, while a reported rule-load rejection is
a valid observation. The C++ client's wrong-arity control returns 2; invalid
keyed-selector configs report native load -1 and Rust load error with process
exit 0. Normal and negative byte equality, empty, disabled, URLENCODED,
unselected response MIME, partial, Reject, target unions, and skipped request
body processing are the 17 paired cases. Prefix rules independently witness
`app` from `apple` in both body scalars, with subsequent TX predicates/logs.

Initial raw stdout/stderr/exit files are in `baseline/`, from the assigned base
and the client sources saved in commit `78721504be9644700078d6ca59f41039e9c0da4e`.
The skipped-phase Rust counterexample is separately labeled `39f33064`; it uses
that exact engine revision plus the later replay client (only the client adds
skip-P2 support). `partial.conf` and `reject.conf` intentionally leave response
access at its default Off; additional `*-enabled.conf` controls explicitly turn
both accesses On. Never infer enabled response coverage from the former two.

Final engine/source revision: `e56e5d7eefebe74884a8fb70e0e43fbd7370b61e`.
Complete final raw outputs, clients, inputs, baseline, and bounded
message-comparison summary: artifact `6b76d6a0-597d-4d80-83a1-304ca7dc7adc`,
SHA-256 `bf6668604e438786763f465511cf917cb8664324b1c72dbf9cc496ba813181be`.
All case process exits are zero. Successful native phase returns are 1, not Rust
`Outcome` values; compare native interventions with Rust outcomes, not integer
spelling. The host continues explicitly after Reject to observe subsequent
phases; this is not a connector forwarding a rejected request.

The ordinary, empty, negative, disabled, MIME, partial/prefix, URLENCODED, union,
and skipped-P2 case message labels agree at measured phase boundaries. Both
engines accept/reject the same tested selectors. Native Reject intervenes at
append (403); Rust reports request Reject at phase two. Native still executes
empty-scalar phase-two predicates after Reject, whereas Rust skips them. Later
cumulative message lists retain this deficit. This is **held, not passed** and
tracked as `REQUEST-BODY-REJECT-PHASE-001`; changing that producer is excluded.
Native error-log text includes nondeterministic IDs; raw logs are retained, but
no byte-for-byte error-log parity is claimed. No native direct body getter,
audit destination, persistent collection, official suite, random population,
streaming behavior, or exhaustive parser/processor coverage is claimed.

`environment.txt` records allowlisted compiler/runtime metadata and linked
libraries; `source-check.txt` confirms the supplied archive digest and all 481
source/header files equal the original archive. Runtime identifies ModSecurity
v3.0.17 (Linux), pkg-config 3.0.17. No native source or official fixture was
modified, no instrumentation or network transaction was used.

## Engineering checks

- At `39f33064035c1e0d2ab22cade482cc4cec91dc29`: five affected-target selections
  (request/response/API regressions and library), nightly fmt, and all-target
  modsec Clippy passed in job `job-0000000000004792`. Its attempted example name
  `basic` does not exist: this was a harness invocation fault, not engine failure.
  Correct `three_transactions` passed in `job-0000000000004793`.
- Clean `cargo build --locked -p modsec --lib` passed at that revision in a
  clean=true container with preheated_from=null and no shared sccache. The exact
  checkpoint was transferred as a Git bundle and verified before the build;
  inherited Cargo settings were preserved. Log artifact:
  `37b52f97-98e5-4050-9549-56b507d76ba2`.
- Latest production revision `e56e5d7eefebe74884a8fb70e0e43fbd7370b61e` adds the
  skipped-P2 snapshot correction. Five new projection tests passed. Full locked
  workspace, correct example, fmt and all-target Clippy are tracked separately
  in `job-0000000000004795`; results must be read before declaring them passed.

## Dependencies and safety inventory (§6.2 / §6.4)

No dependency, lockfile, native build, unsafe contract, unsafe impl, or FFI code
is added or changed. Direct modified unsafe objects: none. Borrowed slices stay
within the transaction/request lifetimes; no raw pointer is introduced.

Indirectly affected project-owned unsafe objects, reached through legal scalar
rules with empty/retained subjects:

| Object | Why in scope |
| --- | --- |
| `modsec::detector::detect_sqli` | Safe wrapper's unsafe call now reachable on an early empty response scalar |
| `modsec::detector::detect_xss` | Same for the XSS wrapper |
| `modsec::detector::modsec_detect_sqli` (extern declaration) | Length-delimited borrow obligations remain unchanged |
| `modsec::detector::modsec_detect_xss` (extern declaration) | Same; unchanged contract |
| `crates/modsec/detector_abi.c::modsec_detect_sqli` | Unchanged synchronous bridge and invocation-local fingerprint storage |
| `crates/modsec/detector_abi.c::modsec_detect_xss` | Unchanged synchronous bridge |

The safe PCRE2 wrapper `modsec::regex::Regex::{is_match,is_match_raw,captures,
captures_global,captures_iter}` may also receive those subjects; the third-party
`pcre2` crate owns its unsafe implementation. There are no project unsafe impls
in changed paths. Rule/transaction Send/Sync and borrowed lifetime invariants
are unchanged, but cross-thread legal execution is appropriate Safety coverage.
Dedicated Safety and second Reviewer are requested through the Driver. This
inventory is not a Safety conclusion. Miri cannot execute the native detector
or PCRE2 FFI; any independent report must state that boundary.

## Actual-main reconciliation (2026-12-18)

Integrated main `dc536386006fdfc4109e6bc54229b15a894605eb`, including #1335
(request submission) and #1374 (regex count admission). The sole textual conflict
was the shared Reject-phase gap record: both historical scalar observations and
upstream partial producer evidence are retained. Relative to that main, `lib.rs`
adds only body readback/Rustdoc and the late request snapshot correction;
`variables.rs` adds only empty response scalar presence; the shared body test
entrypoint adds only the existing body_projection module. The manifest is
identical to main (its audit example declaration is preserved); Cargo.lock is
unchanged. Submission state, INBOUND_DATA_ERROR, URLENCODED_ERROR, audit
serialization and count-admission/evaluator changes remain intact. No producer
fix is attributed to this PR. The legacy attachment Reject-phase discrepancy
remains held, not passed; the newer explicit-submission API is a distinct host
sequence with its own upstream evidence and held exclusions.

### Clarified indirect safety inventory

Project-owned Rust regex methods are **in scope**, not excluded merely because
they call safe dependency APIs. Legal body scalar subjects flow from variable
selection through `evaluate::{match_regex_operand,match_regex_operator,
match_regex}` into `regex::Regex::captures` or `captures_global`; the former calls
`pcre2::bytes::Regex::captures`, the latter the dependency's `captures_iter`.
Related project methods `Regex::{is_match,is_match_raw,captures_iter}` pass byte
subjects to dependency `is_match`/`captures_iter` and are retained in the review
inventory for composed/public readback usage. Project range collection and error
propagation are safe Rust; raw PCRE2 calls/ownership are implemented inside the
third-party dependency. That ownership distinction is not an author Safety
clearance. Dedicated Safety must state each method's tested boundaries and
remaining limitations on the exact published head.

The integrated submission route also permits body-driven rules to reach Geo:
`geo::GeoDatabase::{open,lookup}`, its `Drop::drop`, the lookup
`std::slice::from_raw_parts` conversion, unsafe extern declarations
`modsec_geo_{open,lookup,close}`, C bridge functions of those names in
`geo_abi.c`, and `unsafe impl Send/Sync for GeoDatabase`. These remain indirect
inventory objects alongside every detector wrapper/extern/C bridge listed
above. No direct unsafe object/contract or dependency changed. Miri cannot
execute these native paths. Earlier reports do not automatically clear a new
head; exact-head independent itemwise conclusions are required. Tests/build,
example, Clippy and formatting are recorded separately in the PR, not inferred
from source inspection or historical successes.

### Latest-main reconciliation (2026-12-18, c83e7dbf)

Merged actual main `c83e7dbfaf3dbb09b4853e3e4cb4a01b0a1aae5f` cleanly
in merge commit `583ade9dae68f32ed7e2f86281d420602d7a1f19`; no manual
conflict resolution or projection/producer changes were necessary. Main's TX
capture evaluator, named-member macro selection and configured audit writer
changes are preserved verbatim. The projection delta relative to this main
remains readback/late request snapshot handling and empty response scalar
presence, plus tests and documentation. No dependency or direct unsafe object
was added by reconciliation. The existing indirect regex/detector/Geo inventory
above remains applicable; cumulative audit writer changes belong to incorporated
main, not a new body-specific implementation. Dedicated incremental exact-head
Review and Safety findings are required; earlier executions are not relabeled
as current-head executions. `REQUEST-BODY-REJECT-PHASE-001` remains held.

### Omitted-limit-action reconciliation (2026-12-18, 4e0e1dbd)

Integrated actual main `4e0e1dbd0e5932818f38956d6496db51ea15131a`
cleanly. Its changes since c83e7dbf set the request-body action default to
Unspecified, preserve omitted-action chunk discard without intervention, and
add omitted-action/composed regressions. None removes readback or changes the
late-phase resolver: comparing main directly against an unmerged PR would show
the PR-only additions as deletions, not an actual main-side edit to them.

The reconciled delta against main still contains only borrowed body readback,
late empty/published request snapshots, and empty response scalar presence.
Main's Unspecified default and explicit Reject distinction remain unchanged.
A new permanent regression combines omitted-action oversized discard with
phase-2/3 predicates, phase-5 non-leakage, borrowed scalar readback and the
unchanged original attachment. Existing explicit Reject/access-off controls
remain intact. No dependency, unsafe contract or indirect inventory change.
