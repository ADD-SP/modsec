# Appended argument selector semantics (T-2794)

## Design, scope and dependency

Baseline: `18c88b7a2ca25d455ef21c3a206d0034df72f23b`, containing #1314.
Dependency #1336 was discussed directly with its author and merged from exact
published `b04920f270f3f729ad993e3a9cf5c8c163da42da`; dependency and new scopes are
both retained. Dependency checkpoint: `37184aee019ab12a5f6e78630358bf24b87d979b`.
Production repair: `5cf826b22107fda98f9e21ec43ff78c44e3c20e3`.
Prepared-request unit fixture corrected at `b2a0e64a4786919720aaf9db1cb5a6d3a2aa2189`
(no production change).

Repair ordinary positive, non-chain, non-multiMatch ARGS/ARGS_GET/ARGS_POST
value targets with appended argument selectors. Carry physical occurrence names
through original and appended literal lookups; retain each target's traversal
and replay its effects in selector declaration order. Literal lookups reverse
occurrences; bare/pattern lookups group dictionary members. Appended positions
repeat overlapping occurrences rather than losing them to original-target
ownership. Explicit (non-update) unions keep existing first-selector ownership.
Combined/form name regexes are caseless, as query regexes already were; inline
PCRE modifiers remain operative. No rule IDs, input names/values or fixtures are
recognized in production. No API or dependency changes.

Root causes:
1. Identity restoration excluded updated literals (and used selector spelling).
   Aggregate scheduling lacked independent selector-local traversal.
2. Compiled ARGS/ARGS_POST name patterns omitted default caseless matching.
3. ByMsg updates of bare/literal originals did not create compiled selection IR.
   Fallback slash-key lookup missed appended regexes. Where IR existed, its
   first-selector ownership also erased overlapping appended occurrences.

## Reproduction and measured evidence

Only supplied original v3.0.17 and synthetic offline fixtures were used; no
instrumentation, external traffic or official input/expectation changes.
`provenance.txt` records allowlisted versions, archive hash and Cargo flags.
The C++ client's runtime identity is retained in every `.native.err`.

```
OUT=/tmp/t2794-after bash verification/appended-args-semantics/reproduce.sh
python3 verification/appended-args-semantics/compare.py /tmp/t2794-after --fixed
cargo test -p modsec --test target_update --locked appended_argument_values
cargo test -p modsec --lib --locked appended_positions
```

Baseline was rerun from an immutable worktree (not concurrently edited source):

```
git worktree add --detach /tmp/t2794-baseline 18c88b7a2ca25d455ef21c3a206d0034df72f23b
SOURCE_ROOT=/tmp/t2794-baseline WORK=/tmp/t2794-base-client \
 OUT=verification/appended-args-semantics/before \
 bash verification/appended-args-semantics/reproduce.sh
```

`inputs/`: three families × literal/pattern/bare/count × phases 1/2 × query/form,
13 inputs each. `before/` and `after/` preserve complete raw outputs, including
rejection and excluded fields. Full comparison: 48 files, baseline 30 differing
files; after repair 12 differing files, all exploratory `&ARGS* @rx` admission
cases. These 12 remain open, not passed. Scoped `--fixed`: **36 files / 468 paired
transactions, zero differences** in measured acceptance, phase continuation,
absence of intervention, callback/retained message and logdata order, severity,
tags, TX count/walk/last/snap and transaction ownership. The grouped Rust test
executes the same 468 fixtures and asserts public outcomes, callbacks, retained
messages, TX readback and transaction association. Its baseline native evidence
is not a changed expectation. Empty/missing targets, mixed case, repeated equal
and unequal values, interleaving, decoded names, empty values and independent
transactions are covered. Native raw reference/reason strings are retained but
not compared; offsets, audit/persistence and all other host APIs remain HELD.
These are deterministic author fixtures, not formal random verification.

`minimal/` preserves three one-field counterexamples and both versions' outputs.
Run either client from the reproduction script against each `.conf` with
`'/?BaSkEt=one'`: literal baseline reports `ARGS:basket`, native/fixed
`ARGS:BaSkEt`; pattern baseline has no match, native/fixed match; bare baseline
TX.count=1, native/fixed=2. Use `/tmp/t2794-base-client/target/debug/combined-probe`
for the immutable baseline and `/tmp/t2794-probe/{native,target/debug/combined-probe}`
for native/fixed. `count-admission.conf` independently removes append and still
shows native acceptance/Rust rejection, proving that exploratory gap is distinct.

The small comparator checks exact ordered observation/metadata streams and
validates phases separately. Known-answer controls distinguish changed values,
missing TX observations and failed phases. An altered copy of a native output
must fail. Exactly 48 files are required; `--fixed` explicitly prints all 12
HELD admission files, never treats them as compatible. `generate.py` preserves
the initial five-input exploratory construction only; the committed expanded
`inputs/uris.txt` is the authoritative 13-input fixture (not generated on replay).

## Checks (tracked separately)

- `cargo test -p modsec --test target_update --locked`: 131 passed after repair
  before adding the grouped test; prior attempt had 2 plural-metadata regressions.
  Restored original literal plural projection, reran, all 131 passed. No old
  assertion or official fixture was weakened.
- New grouped test: 1 passed / 468 paired fixtures, 131 filtered at production
  checkpoint; all normal/empty/mixed/interleaved paths actually executed.
- Initial `cargo test -p modsec --lib --locked`: 327 passed, 1 failed in the new
  test because raw Request::with_uri does not parse query arguments outside a
  transaction. Corrected fixture to with_argument_sources; targeted unit rerun
  passed (1 test / 327 filtered). No production workaround.
- Clean locked offline production build **passed** on `5cf826b2...`, fresh
  `create_container(clean=true)`, no preheat/sccache. Source archive SHA256
  `46676f4ec23ec2108e36801f94147571a5b35049a7f6a6880d743b197410c5e7`;
  extracted to empty `/tmp/check` (scratch default revision was older, not used).
  `cargo vendor --locked --offline /tmp/t2794-vendor` reused locked local sources.
  Command: `cargo build -p modsec --locked --offline --config
  'source.crates-io.replace-with="vendored"' --config
  'source.vendored.directory="/tmp/t2794-vendor"'`.
  Log artifact `634a7c7c-5653-4b2d-ab72-c0b070ce27b6`. Production is unchanged
  by the subsequent unit-fixture correction; clean build evidence is reusable.
- Nightly format check passed before unit-fixture correction; reformatted that
  correction. Final fmt, full library/workspace tests (including §2.1), affected
  all-target Clippy `-D warnings`: **HELD pending current-head check job**.
- Independent counterexample/variant verification, reviewers and Safety: HELD.

## §6.2 / §6.4 inventory

Cargo manifests and lock unchanged. No new/upgraded direct, transitive, build or
dev dependency; 14-day new-version admission does not trigger. Existing pinned
sources/licenses/native ABI reused; no new dependency risk claim. Reference
libmodsecurity is linked only by verification C++, never production Rust.

No project unsafe function/block/impl, ABI or C object is added/modified.
Direct changed safe objects: `compile::compile` ByMsg lowering,
`target_list::NameMatch::compile`, `Compiled::select` / `select_with_appended`,
`evaluate::request_headers` candidate identity/traversal/retained/action projection.
Conservative complete indirectly affected project-owned unsafe/FFI inventory:

| Object | Reachability/invariant |
|---|---|
| `modsec::detector::detect_sqli(&[u8])` | Safe wrapper containing unsafe call; additional selected argument bytes may reach it |
| `modsec::detector::detect_xss(&[u8])` | Same |
| `modsec::detector::modsec_detect_sqli(*const c_char, usize)` | Unsafe extern; live slice extent borrowed synchronously |
| `modsec::detector::modsec_detect_xss(*const c_char, usize)` | Same |
| C `modsec_detect_sqli` in `crates/modsec/detector_abi.c` | Indirect bridge; invocation-local fingerprint, no retained input |
| C `modsec_detect_xss` in same file | Indirect bridge; no retained pointer/handle |

There are no project unsafe impls. Regex wrapper uses the existing safe pcre2
API; third-party native PCRE2 and transformation dependencies remain indirect
foreign code, no project pointer/lifetime/Send/Sync guarantee is changed. Name
patterns receive borrowed original keys; operators/transformations receive owned
or borrowed valid byte slices as before. TX/message projections copy identity,
not recover it from equal values. Dedicated Safety must independently assess
all six inventory objects at the final exact head, including changed selection
reachability, lifetimes, invalid returns, empty bytes and concurrency. Ordinary
or clean-build success is not §6.4 evidence. Second reviewer and dedicated Safety
will be routed through Driver; no self-approval or merge.

## Remaining scope

- The seven isolated fresh differences were not accessible: linkage, exact-input
  ingestion and independent revalidation remain **HELD**, not asserted resolved.
- Exploratory regex collection-count admission is separately recorded and open.
- Chains, multiMatch, negative operators, updates involving TX/RESOURCE/headers,
  name collections, arbitrary explicit unions and unrelated selectors retain
  their previous scopes; no expanded compatibility claim.
- §5.1 independent verification and any subsequent integrated random scope remain
  open. #1336 Safety clearance is not inherited merely by merging its code.

## Published T-2787 follow-up (additional scope)

Received published artifact `adfb0919-4a65-4009-86e8-abdc29576433`, SHA256
`3b2006642db0125384e902fdaa33fcbe97e08dc8f4d7a99cffceb1b1041ef5f1`.
Original discovery version: `da3a5173b552570f4a17e6f3c827643c5d0917cb`.
Its independent report is preserved unchanged; the following are new author
measurements, not an independent validation of this repair.

`bash verification/appended-args-semantics/t2787-followup/reproduce.sh` builds
both retained public-API clients and replays all 12 published reductions plus
three new author occurrence-order, interleaving and empty-value controls. No
client instrumentation or official rule changes. `before/` is the independent
author replay on e6c6132b; `after/` is 80c4e043, each preserving stdout/stderr
and exact commands/URI/body. Native stderr contains original engine version and
uncompared diagnostics; Rust stderr includes extra host readbacks, not asserted
comparable to native. Both engines complete phases 1–5 on two transactions.

On e6c6132b: appended overlap and ById spelling already agree; ByMsg mixed-case
literal traversal still differs. Legacy whole-rule pattern scheduling overwrote
selector-local replay order. Moving authoritative selector-local scheduling after
legacy projection fixes this general precedence error (80c4e043b191833d491b36569ef40bcb5519b34d).
All eight value/identity reductions and three own controls now have equal raw
stdout and zero exits; the three positive name multiMatch reductions still
differ, while their negative control agrees. These are explicitly OPEN in
T2794-NAME-MULTIMATCH-001, not compatibility passes. The single-field no-append
multiMatch case proves separation from appended-selector ownership; detailed
round semantics remain HELD. No independent verifier conclusion is replaced.
A permanent grouped Rust regression covers literal order, physical spelling,
overlap, miss and reused-ruleset empty transactions.

Additional clean locked offline build at 80c4e043 **passed**, fresh
`create_container(clean=true)` with no preheat/sccache. Exact same vendor command
as above; git-archive SHA256
`f965ba8ff61f29734b5c7a3dbd28cd789a14de2435764559b78093c8207a62d3`.
Log artifact: `cb9ca50c-9710-474d-a819-cb34a40aad22`.
Previous final-check job `job-0000000000004818` at e6c6132b passed library 328,
target_update 132, workspace (including §2.1), nightly fmt and affected all-target
Clippy. Those results are historical, not a claim for the subsequent scheduling
change. Current source checks: `job-0000000000004823` at 80c4e043; final results
recorded below. Direct/indirect §6.4 inventory above is unchanged.

### Final implementation checks (supersedes pending entries above)

All following source checks use `80c4e043b191833d491b36569ef40bcb5519b34d`,
locked dependencies and inherited GNU `-D warnings` settings; subsequent changes
are evidence/docs/replay-only and do not invalidate engine checks.

| Check | Command | Measured result / evidence |
|---|---|---|
| Clean build | `cargo build -p modsec --locked --offline` with vendor configs above | PASS; clean container, artifact cb9ca50c-9710-474d-a819-cb34a40aad22 |
| Affected target | `cargo test -p modsec --test target_update --locked` | PASS, 133 tests; artifact 5520d36d-0fe2-4b38-8bda-a8e158c997f2 |
| Workspace / §2.1 | `cargo test --workspace --locked` | PASS, includes 328 library tests and `section_2_1_get_post_get_ruleset_is_transaction_local`; artifact bd4d6012-edad-4e4e-bbfd-906ae877a5c7 |
| Format | `cargo +nightly fmt --all -- --check` | PASS; artifact 0ebfe4f2-3572-4201-81ff-c34ed098cf66 |
| Affected Clippy | `cargo clippy -p modsec --all-targets --locked -- -D warnings` | PASS; artifact ca153766-db75-4b70-acf2-7a44d7476013 |

Job `job-0000000000004823` exit 0; status artifact
`dfdf36a4-fe6d-4d61-90ee-53a99c552dae`. Normal/boundary/error paths and existing
regressions passed without assertion changes. Earlier scoped 468 paired fixture
regression remains passing in the final target. No independent/Safety result is
claimed; those and original isolated-case linkage remain HELD. Added replay
script is also exercised from the documented shell entry point, using ordinary
synthetic data only. No additional dependency or unsafe reachability change.

## Mainline refresh after publication

Merge base advanced to `f2487b672b79874205ccfd4354fa2d1fdec50e63`.
The sole textual conflict was retained argument metadata in evaluate.rs.
Resolution preserves both selector-local appended ordering and mainline's
standalone aggregate ARGS retained-context logic: appended contexts take
precedence when present; otherwise the existing mixed/aggregate/legacy fallback
remains intact. Mainline #1336, aggregate JSON/form behavior, executable action
and GEO changes are retained, without changes to their tests or expectations.
New validation is required; historical results above are not new-head results.

Inventory correction/supplement: the historical statement that there are no
project unsafe impls applies only to the earlier checkout, not this integrated
revision. The integrated mainline contains geo::GeoDatabase's Send and Sync
impls. Conservatively include the indirectly reachable GEO path in dedicated
Safety scope: safe GeoDatabase::{open,lookup}, Drop::drop; unsafe declarations
geo::{modsec_geo_open,modsec_geo_lookup,modsec_geo_close}; the corresponding
three C bridge functions in crates/modsec/geo_abi.c; and unsafe impl Send and
Sync for GeoDatabase. Selector changes may change which valid byte slices reach
@geoLookup. No GEO contract, bridge, layout or dependency is modified by the
conflict resolution. Detector objects and safe PCRE2 paths in the earlier
inventory remain included. Native maxminddb/PCRE2/libinjection dependency paths
are indirect foreign dependencies, not newly authored project unsafe objects.
Dedicated exact-head review must reconcile this expanded inventory; no prior
Safety conclusion is asserted to cover it. No Cargo dependency changes were
introduced by this refresh. Independent verification and all excluded/HELD
scope above remain open.

## Current-main integration (2026-12-18)

Real three-way check: `git merge-tree --write-tree 7648b3cd05e83987669bacace7368bce24d8428d 3fc87795dfa61f4c24bdc4fa395b46a9a764e99b`
returned exit 1, tentative tree `390ebf2e7fc4106b56948d27c95619013fc90ad7`:
only evaluate.rs conflicted. `git merge --no-commit --no-ff 3fc87795dfa61f4c24bdc4fa395b46a9a764e99b`
confirmed that conflict. Resolution keeps both independent match arms: updated
argument candidates retain their actual family and physical key; GEO candidates
retain current-main's canonical `GEO:` family and actual key. The guards are
disjoint (updated_argument_values covers ARGS/ARGS_GET/ARGS_POST only).
Current-main compile.rs, GEO tests, base64 transform fix and their evidence are
retained without modification. No additional dependency or unsafe object/contract
change; the expanded direct/indirect inventory immediately above still applies.
New-head build, tests, fmt and Clippy results are pending execution, not inherited
from the historical source checks. Independent/Safety conclusions and all prior
HELD scope remain required.

Integration checks completed at source checkpoint
`6b1b622dfb440e8ae05fe84ebbe6e590f4044db8` (subsequent ledger-only
commit does not change tested source/configuration):

- Clean container (`clean=true`, no preheat/shared sccache), locked offline
  affected build PASS: artifact `ad607bcc-e92a-4b9a-a8e7-6a1b227357ee`.
  Initial missing offline Cargo source and its local-vendor resolution are
  retained in `e7562f11-e110-4468-b31b-4b59acafe84f`; no network needed.
- Job `job-0000000000004840` PASS, inherited Cargo settings unchanged:
  `cargo test -p modsec --test target_update --locked` (133 passed),
  `cargo test --workspace --locked`,
  `cargo run -p modsec --example three_transactions --locked`,
  `cargo +nightly fmt --all -- --check`, and
  `cargo clippy -p modsec --all-targets --locked -- -D warnings`.
- Raw logs respectively: `f7de687f-fea8-49f0-8e5a-77cc16e0c3c4`,
  `31b2179e-df7a-40bf-a34f-47d5c5708177`,
  `f89c6f62-4c93-429d-acdf-4a41be3ed72d`,
  `30d74919-14ae-4e5f-be0e-298ee4ce1f8b`,
  `82410017-d266-40fb-917c-f66f853a4f58`.
  Command/version metadata: `47fc8202-0c92-42b0-aecb-b3102c2e2280`,
  `36b2f4e2-9884-4fd8-974f-7276d68d677f`.
- Three-way conflict evidence: `6ddcec53-eea6-44b6-99ec-4af5762f5207`.

These are author validation results, not independent review or Safety approval.
Prior isolated-case linkage, open gaps and excluded scopes remain HELD/OPEN.

## Integration with actual main 805fc99e (2026-12-18)

Merged `805fc99e3aa21e535d4261e0041a30a066767040`; source checkpoint
`e445ee80dccb0f8421d764870eae0aae48c25646`. The sole conflict was retained
metadata selection in evaluate.rs. Resolution preserves mainline's ordinary
bare ARGS_POST dictionary context and appended-selector context precedence.
No unsafe/FFI contract, dependency or lockfile changed; the preceding complete
indirect detector/GEO/Send/Sync inventory still applies and needs incremental
independent assessment. No blanket Safety closure is claimed.

Clean container, no preheat/shared sccache: `cargo build -p modsec --locked
--offline --config /tmp/vendor-config.toml` passed. Exact source Git archive
was extracted into an empty directory; Cargo sources came from locked offline
`cargo vendor`, not a network or dependency update. Source archive SHA-256:
`68959469480f5c54f4fa5b2fc20732debb97e9833e87d899c66db6c1f81a4ab4`.
Build/version log: artifact `61816189-d907-464d-a507-e18bf767aed1`.

Job `job-0000000000004870`: target_update passed; workspace failed two inherited
message_logging assertions that ctl:ruleEngine On/Off and SecRule use must be
rejected. Actual main has the same stale tests and now supports those modes.
Raw target log `5477b4c4-9c00-4d2d-8e50-0019d9fe21d5`; workspace failure
`8bf863c8-2f75-4f03-9d69-38c035f4e4e6`. Reconcile only these project-authored
capability assertions: keep invalid values rejected and assert supported
SecRule DetectionOnly prevents deny while retaining its message. No official
input or expectation changed. Targeted `cargo test -p modsec --test
message_logging --locked --offline ctl_rule_engine`: four passed after test
reconciliation (initial scratch Request constructor byte/string type error
corrected before this run). Workspace remainder, example, fmt and Clippy are
pending the next job; not passed by inheritance. All prior OPEN/HELD scopes,
including exact isolated-case linkage and independent new-head review, remain.

### Completed integrated checks

At `6c049c841433be7563d59a0569a579b1c24d7c10`, job
`job-0000000000004873` completed all four checks with exit 0, inherited Cargo
settings, locked/offline dependencies (formatting uses installed nightly):

- `cargo test --workspace --locked --offline`: PASS, raw log
  `4dbdb003-0ab5-4c68-a834-fca30875b503`.
- `cargo run -p modsec --example three_transactions --locked --offline`: PASS,
  raw log `29420144-2419-4687-b5ae-bd48756984fe`.
- `cargo +nightly fmt --all -- --check`: PASS, empty log
  `363cc4ae-8f6e-4e9f-a47b-34bd49aa7783`.
- `cargo clippy -p modsec --all-targets --locked --offline -- -D warnings`:
  PASS, raw log `7b96198f-a746-44d0-bcc6-d770eaa06077`.

Command archive `d1306163-9f37-4fe0-9f8b-4a4b80136bf7`; step exit status archive
`30f7f81e-0200-443e-b5f1-be6f80bad637`. These replace only the pending checks
above; source clean-build evidence remains applicable (subsequent source delta
is solely the two project-test capability assertions described above). This
ledger-only update does not change code, tests or configuration. Actual main
refresh still reports `805fc99e3aa21e535d4261e0041a30a066767040`.
Independent exact-head review, original-case linkage and applicable Safety
closure remain HELD; no earlier independent conclusion is overwritten.

### Actual main 078f0ec reconciliation

Merge commit `8d497f2c15c075825c152561573e1f6cf5785ecb` integrates actual
main `078f0ec1494956c34b8e8c3a90bbc59bb585ef80` (#1355 GEO selectors and
#1350 ctl filtering). One evaluate.rs conflict: preserve physical appended
argument identity alongside GEO count identity, and OR both GEO replay and
appended-selector replay predicates. compile.rs merged automatically.
No dependency or unsafe-contract changes. The complete indirect native
inventory in the earlier GEO reconciliation section still applies.

Affected `cargo test -p modsec --test target_update --locked --offline`
passed all 133 tests with inherited Cargo settings; artifact
`dc762195-4968-44f5-921d-0175a942319f`. Nightly fmt check passed. New integrated
workspace/Clippy and exact-head native composed fixture checks remain pending.

Earlier native composition job `job-0000000000004886` failed compiling
the supplemental test: E0382 moved snapshot PathBuf. No native tests ran.
Raw failure archive `bba92004-c8e3-48da-9ff1-b5809591a75f`. Correct the
fixture to borrow its path at unlink and recreate the copied snapshot before
each new ruleset load; no engine change or ordinary input/expectation change.
Exact-head rerun pending. Independent review/Safety and prior isolated-case
linkage remain HELD; open gaps remain open.
