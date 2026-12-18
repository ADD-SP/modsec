# T2886: active redirect retained messages

## Design and provenance

Gap: `REG-UPDATE-ACTIVE-REDIRECT-RETAINED-001` (still open pending independent
integrated retest). Base `960803a7f` includes #1378 admission and #1388 cancellation;
neither compiler admission nor cancellation lowering is changed here.
Engine fix: `440e0391f1e41e07851a63679767cc4d0f7407ff`.
Final test/probe change: `ff863872d72d78ef65c499530d7e71a3e42701d4`.
The subsequent archive and report commits do not change executable source.

An active redirect returned before the common message-save gate, unlike the
canceled redirect path. Defer only the return: finish the existing metadata
expansion, save the disruptive record and collection keys, then return the same
intervention without running later rules. Active and canceled redirects suppress
ordinary server-log delivery. DetectionOnly remains ordinary. This also repairs
ordinary declared redirects through the same path, without special rule IDs or
payload recognition. `RuleMessageDecision::Redirect` now identifies the effective
legacy context with its status; downstream exhaustive enum matches need updating.
No API borrowing or synchronization contract changes.

## Paired public-API evidence

`paired-evidence.tar.gz` preserves raw results, inputs, manifests, exact adapter
sources and logs. `t2886/before` reproduces the original T2866 inputs on the base;
`t2886/variants-before` preserves additional reduced variants on that base.
`t2886/checkpoint-pairs` runs the committed eleven-case input on engine fix 440e0391f.
Original T2866 case 3 is copied unchanged as `inputs/cases.json#1`.

Native is pristine local v3.0.17, linked from `/usr/local/lib/libmodsecurity.so.3`;
source archive SHA-256 is
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
The manifest retains compiler versions, dependency lock hash, source hashes,
linkage and build commands. No oracle instrumentation or upstream edits.
Only inert synthetic local inputs were executed; no URL was fetched or followed.

Nine execution comparisons agree on the adapter's partial observations (load,
phase interventions/status, retained records, callback classification and phase
association). One invalid empty-message case is rejected by both. One preexisting
admission difference remains: case 9 uses a TX macro in the redirect destination,
accepted by native but rejected by Rust. It belongs to the existing
`REG-UPDATE-ACTION-REDIRECT-001` admission scope, not this retention fix. It is
preserved, not skipped. Case 11 uses a supported REQUEST_METHOD destination macro
and updated setvar, and agrees. The paired command exits 1 because results are
partial and include that admission difference; it is not an all-pass result.
Synthetic fixtures omit expected assertions; adapter-generated default predicates
can fail on both sides even where actual observations agree. Raw assertion results
are preserved separately, not counted as compatibility failures or passes.

The fixed-input `probes/native_metadata.cpp` additionally checks native public
RuleMessage severity, revision, version, tag, expanded text/data, disruptive flag,
status/path and invalid-rule rejection. Actual output is archived as
`t2886/native-metadata.log`. Rust permanent tests assert corresponding fields,
audit-only/silent controls, repeated actions, ordinary redirect, DetectionOnly,
interruption and GET/POST/GET isolation using one immutable ruleset. These tests
supplement adapter limits; they do not prove complete log or audit equivalence.

### Reproduction

```sh
export CARGO_NET_OFFLINE=true
cargo build -p modsec-reference-regression-replay --locked
python3 verification/modsecurity-regression/paired.py \
  verification/gaps/evidence/T2886/inputs \
  --selection verification/gaps/evidence/T2886/selection.json \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/t2886-pairs
# Expected adapter exit 1: partial coverage and preserved case-9 admission difference.
g++ -std=c++17 -Wall -Wextra -Werror \
  verification/gaps/evidence/T2886/probes/native_metadata.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/t2886-metadata
/tmp/t2886-metadata
cargo test -p modsec --test target_update active_redirect --locked
```

## Checks (commands, revisions and scopes kept separate)

All Cargo runs inherit image Cargo settings; offline and locked, without replacing
RUSTFLAGS. Clean scratch build used `clean=true`, without shared sccache. Its first
attempt lacked offline registry data; copying the existing local registry cache
and index, without changing dependencies, allowed the identical build to pass.

| Check | Revision | Command / scope | Outcome |
| --- | --- | --- | --- |
| Clean build | 440e0391f | `cargo build -p modsec --locked`, clean scratch, offline | pass; artifact `d744745e-a2ec-4ceb-8959-795713661e05`; initial missing-cache log `c3921642-2976-43c3-9628-e2d8bf4e5ac3` |
| Affected regression | 440e0391f | `cargo test -p modsec --test target_update --locked` | 143 pass |
| Tests / §2.1 | ff863872d | `cargo test --workspace --locked` | pass, includes phase1 and all existing workspace regressions |
| Clippy | ff863872d | `cargo clippy -p modsec -p modsec-reference-regression-replay --all-targets --locked -- -D warnings` | pass |
| Format | ff863872d | `cargo +nightly fmt --all -- --check` | pass |
| Adapter controls | ff863872d | `python3 -m unittest discover -s verification/modsecurity-regression -p 'test_*.py'` | 63 pass, including fault controls |
| Coverage | ff863872d | `cargo llvm-cov -p modsec --test target_update --test message_logging --test phase1 --locked --summary-only` | pass; scoped total line coverage 57.36%, not final-acceptance coverage |

Combined logs: job `job-0000000000005003`, archive artifact
`151677e9-87ff-4df0-9a0b-bc4b35506ab7` (SHA-256
`24f7e32519183402ccca13ce15dec554f15b2a5cf132e23cabd16a0e99e11a2b`).
No dependency or Cargo.lock change: §6.2 introduces no versions requiring age
admission. No new or modified unsafe blocks, functions or impls. Changed engine
and metadata code is safe Rust. §6.4 indirect reassessment must cover the newly
reachable common message-retention/observer path after redirect; no detector,
GeoDatabase FFI or unsafe Send/Sync implementation is changed. Independent Safety
Agent must confirm the actual per-object scope on the published head; this is not
an independent safety conclusion.

## Limits

Rapid iteration; §2.2 is not met. No full official/CRS or random campaign claimed.
No Gap closure or independent acceptance claimed. Chained redirect semantics,
unsupported destination macros, full audit serialization and complete debug/error
log equivalence are not established by this bounded repair. Existing regressions
are preserved. Future differences require their own measured evidence.

## Review follow-up: same-rule ordering (PR #1400)

Review 6408709935 and comment 7837566494 requested stopping the action loop at
the first redirect. Actual pristine v3.0.17 public API results do **not** support
that change. Five fixed ordinary synthetic controls in `order-inputs/` were
executed using `probes/native_order.cpp`, without instrumentation or redirect
traffic. `order-results/` retains raw native stdout/stderr, Rust output, versions,
input/probe hashes, linkage and commands. Each ruleset is reused for GET/POST/GET.

| Input | Native and Rust observation on GET |
| --- | --- |
| multiple | redirect apple, pass, redirect pear returns pear, status 418; TX fruit seed |
| two-redirects | pass, redirect apple, redirect pear returns pear, status 418 |
| post-setvar | pass, redirect pear, setvar fruit=apple retains fruit-apple and TX apple |
| pre-setvar | setvar fruit=apple, pass, redirect pear retains fruit-apple and TX apple |
| declared-post-setvar | declared redirect followed by setvar retains fruit-apple, TX apple; status 307 |

All GETs retain exactly one disruptive message; subsequent rule 288632 does not
execute. POST retains only that subsequent rule's ordinary after- message, with
empty TX fruit; the next GET repeats the original result. Thus an early action
loop break would introduce a demonstrated incompatibility. No production change
is made for this feedback; continuing the same-rule actions is intentional. The
phrase “defer only the return” refers to host/rule return, not same-rule cutoff.

`order_controls.py` asserts exact known-answer output for five cases (15
transactions), and checks missing arguments, missing input and rejected empty
message controls (three fault paths). It is a fixed-input probe, not a general
compatibility classifier. Rust's
`active_redirect_same_rule_order_matches_native_public_api` uses the identical
files, checks intervention/path, TX state, messages, logdata and disruptive flag.
Initial local compile lacked an Outcome import and fmt initially found a long
line; both were fixed before the successful targeted run (1 passed, 143 filtered).
No arbitrary runtime-error action or complete observer/audit equivalence is claimed;
the empty-message load-error control and existing regressions remain preserved.
No dependencies, public API or unsafe production paths changed in this follow-up.

Reproduce from repository root:

```sh
g++ -std=c++17 -Wall -Wextra -Werror \
 verification/gaps/evidence/T2886/probes/native_order.cpp \
 $(pkg-config --cflags --libs modsecurity) -o /tmp/t2886-order
python3 verification/gaps/evidence/T2886/probes/order_controls.py /tmp/t2886-order
CARGO_NET_OFFLINE=true cargo test -p modsec --test target_update \
 active_redirect_same_rule_order --locked -- --nocapture
```

These bounded self-observations request independent reassessment; neither review
is represented as resolved by its reviewer, and the Gap remains open.

## Main integration (2026-12-18)

Merged main `6191ef2c4b225b07b6fad5848bac459ec2801c81` at
`48c182f8c`; actual shared ancestor was `960803a7f41c46230d80b8ed88a07e58c821bc21`.
The redirect-arm conflict was resolved by preserving main's declared-path macro
expansion/NUL truncation and this PR's deferred return through message retention.
No compiler admission or cancellation changes were reimplemented. The new
`declared_redirect_macro_expansion_preserves_audit_only_retention` regression
checks their composition with audit-only logging and reused-ruleset GET/POST/GET.
Its targeted offline locked run passed (1 passed, 152 filtered) at
`d5b4b6e8065c46ad5c2a1508b26601d3ead3c80a`.

Integrated validation on that revision: job `job-0000000000005025` runs the full
target_update/request_count suites, affected build and workspace tests including
§2.1. Its Clippy package selector was discovered to be misspelled; corrected
Clippy, nightly fmt and native fixed-probe controls are separately queued as
`job-0000000000005027`. Pending results are not passes. Source/configuration and
command are archived by those jobs; no dependency/lockfile or unsafe changes were
introduced by conflict resolution. Earlier reviews resolved the same-rule cutoff
objection on `e789d918240dc39180109471e1528a2934fc14e2`; current integrated head
still needs incremental independent review. The Gap remains open.

### Completed integrated checks

Both jobs have completed on source revision
`d5b4b6e8065c46ad5c2a1508b26601d3ead3c80a`; later report-only edits
do not change the tested code or configuration. All commands inherited Cargo
settings and used `CARGO_NET_OFFLINE=true` and `--locked` where applicable.

| Check | Command | Outcome |
| --- | --- | --- |
| Affected tests | `cargo test -p modsec --test target_update --locked` | 153 passed |
| Adjacent regression | `cargo test -p modsec --test request_count --locked` | 210 passed |
| Affected build | `cargo build -p modsec --locked` | passed |
| Workspace / §2.1 | `cargo test --workspace --locked` | passed, including doctests |
| Clippy | `cargo clippy -p modsec -p modsec-reference-regression-replay --all-targets --locked -- -D warnings` | passed in corrected job 5027 |
| Formatting | `cargo +nightly fmt --all -- --check` | passed |
| Native fixed probe | compilation and `order_controls.py` commands above | five known answers / 15 transactions / three fault controls passed |

Job 5025 terminated with exit 101 **after** successful workspace tests because
the Clippy package selector was `modsec-reference-replay` (nonexistent).
This invocation error does not invalidate its preceding passes. Corrected job
5027 passed with exit 0; no source change was needed. Both terminal output
streams were drained. Raw logs (including versions, commands, revision and
individual results): artifact `be2b920f-2c8e-4622-acee-04690b24699f`
(job 5025) and `501ffb9a-5804-429d-9d72-c3d29c9db855` (job 5027).
The integrated build uses the routine job environment, not a new uncached
build; earlier clean affected-build evidence remains separately scoped above.
Independent integrated-head review and Safety delta assessment remain pending;
no Gap closure or broader compatibility claim is made.

## Actual current-history refresh (response to 7838441694)

The earlier integration used only main `6191ef2…`; it did **not** include
#1403/#1393. This refresh merges the granted T-2913 checkout, verified at
`e004aee19701ef9de863d23c588474fc4e8ffa43`, in merge `f02dde2d8f6b5ee63cf9195cc307eaff906ba710`.
That history includes #1403 SecAction default-assignment ordering, #1393 literal
combined-argument traversal, #1401 IP assignment metadata, #1402 audit runtime
control and #1395 request-body append. Git merged without conflicts; no production
code was rewritten during this refresh. The source SHA is an ancestor of HEAD,
not just a tip comparison. No further unrelated-main chasing is planned.

Impact: #1403 inserts default assignments before SecAction's disruptive action;
this PR now returns redirects after retention. New regression
`secaction_default_assignments_compose_with_redirect_retention` checks that the
default overwrites the explicit assignment before destination/message expansion,
executes the default increment exactly once, retains disruptive metadata for
log/audit-only, omits silent records, suppresses server-log delivery and subsequent
rules, and reuses the ruleset for GET/POST/GET. The fixed input configs and native
raw outputs are in `refresh-inputs/` and `refresh-results/`. The unchanged native
public probe compiled with the command above was run on all three configs;
native v3.0.17 agrees on nine interventions and retained records. No oracle
instrumentation or traffic was used. The Rust `--nocapture` run is preserved.

The first test attempt incorrectly expected SecAction's *legacy* `messages()`
view to exclude `nolog,auditlog`. Existing SecAction compilation marks `auditlog`
as log-enabled; the native retained view also contains this record. The corrected
assertion explicitly requires that legacy record while independently asserting
server-log suppression. No production workaround or skipped case was added.
The failed attempt is preserved in `refresh-results/initial-targeted.log`.
Full logging-view equivalence remains outside this bounded comparison.

#1393 changes matching/capture/action scheduling before redirect handling, so the
full `request_count`, `arguments`, `target_update`, default-action, message/audit
and workspace tests are requested on the composed revision, not assumed covered
by old-head results. Targeted composition: 1 passed, 153 filtered out. Broader
build/tests/Clippy/fmt are pending a new job. No lockfile or dependency-version
delta exists; main adds an example target only. No direct unsafe edits here;
indirect scope must be independently reassessed, especially main's new request
body and audit paths. Existing evidence is not represented as a current-head
Safety clearance. Gap stays open; §2.2 is not met.
