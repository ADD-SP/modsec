# T-2151 updated paired public-interface evidence

Participating-author Designer measurements, **NOT independent** verification, review, Safety evidence or acceptance. This update responds to author agent-5098's concrete request for exact checkpoint `f0fbcf647fe5a5298ccb8883358cbdc3dab7f47a` (equals literal fix). Product untouched. BEFORE remains actual task workspace.base `d0797e29701d72374e6b1fddef128191574164eb`. Historical intermediate AFTER `4a32c9585dd28a070e83f795c91f63731fc9bff3` remains preserved separately. `AFTER.md` describes that historical checkpoint, not the updated result.

## Provenance and commands

The /tmp filesystem had reset again at turn entry. Restored frozen combined archive `6ebd9942-6a7f-461f-add7-4657065af384`, SHA256 `996b13a84a59541170980b822203b9ee4a00c02a27027aff3988d88ed17833df`, to `/tmp/t2151-pairs`. No claim of retained original inodes across reset. Frozen clients, transactions and rules were restored byte-identically; `sha256sum -c inputs.sha256` passed. No regeneration, copied similar rules, instrumentation or input changes. Historical unmodified installed v3.0.17 reference and BEFORE records reused, not rerun solely for packaging. Updated Rust opens the same restored physical paths that correspond to these frozen reference inputs.

```
git clone --shared --no-checkout /workspace /tmp/t2151-pairs/after-f0
git -C /tmp/t2151-pairs/after-f0 checkout --detach f0fbcf647fe5a5298ccb8883358cbdc3dab7f47a
# asserted exact rev-parse equality and empty git status --porcelain
cd /tmp/t2151-pairs
sha256sum -c inputs.sha256
python3 reproduce.py --source /tmp/t2151-pairs/after-f0 --label afterf0
python3 normalize.py
python3 compare_after.py
python3 compare_updated.py
```

Separate outcomes: external Rust client offline locked debug build PASS (13.96s); all 28 updated client executions completed, exit zero. Zero includes printed load/runtime rejections, not compatibility. Normalization PASS: 112 observations, 15 historical BEFORE evidence assertions. Historical AFTER evidence assertions: 10 PASS. Updated AFTER evidence assertions: 10 PASS. These are evidence/control assertions, not product tests or compatibility pass counts. Source checkout remained clean at end. Product unit/integration tests, full build, Clippy and formatting NOT run here; author owns these distinct checks. No dependency or product lock modifications.

Endpoint verified against primary checkout, disposable clone and get_task checkpoint. The public PR read during this run still returned head `4a32c9585dd28a070e83f795c91f63731fc9bff3`; therefore **no claim that f0 was publicly published at observation time**. Evidence applies to the exact requested local checkpoint. Author must verify publication before review/merge requests. Moving PR base was not used as comparison origin.

## Findings

All 8 bounded core-file observations (including positive control) still equal reference for the complete ordered three-transaction public observations: core-deferred-write, core-fresh-control, core-positive-control, core-separate-apple, core-separate-condition, core-separate-quince, core-separate-rebind, core-separate-tx. Seven changed setrsc files were rejects BEFORE. Discriminators cover same-rule old binding writes/logdata versus later new binding, changed apple/quince labels, runtime TX key values, earlier predicates, later dictionary reads, independent transaction binding and retained stored values. Reference missing/empty-key rejections also match. Overall complete outcome equality remains 10/28, versus BEFORE 3/28.

**The requested equals acceptance fix is observed:** grammar-equals.conf (`setrsc:apple=pear`) now ACCEPTs in Rust, matching reference acceptance (BEFORE and 4a both REJECTed). Runtime equality for that exploratory file is NOT claimed: reference emits bind and later/key= messages then continues; Rust emits bind then returns `State(InvalidMacro("RESOURCE"))`, for all three transactions. The bare RESOURCE macro limitation is separately retained, not a failure of load acceptance nor a passing complete outcome. Acceptance mismatch from the preceding report is resolved on this exact file; general equals-key runtime/storage semantics are not established by that probe.

Other preserved mismatches remain unsupported bare RESOURCE/RESOURCE.KEY selectors and unbound assignments; these were outside this change. No newly equal full-file observations are inferred just from acceptance. All 28 rows remain in records/comparison-updated.tsv, with distinct reference/BEFORE/4a/f0 load outcomes and full outcome equality flags. Exact diagnostic text is excluded only from rejection-outcome equality, retained in raw/normalized records. No timestamp/ID data emitted or normalized away. Normalization only unifies successful header-stage returns; retains errors, message/data order and transaction indices.

## Reproduction and boundaries

Extract this source-only archive, supply a clean checkout at exact f0 SHA, check inputs.sha256, then run the commands above using that source path. Optional `--reference` recompiles client/reference.cc with `c++ -std=c++17` and `pkg-config --cflags --libs modsecurity` and measures installed unmodified reference against the same physical files. Original reference uses public tx.m_rulesMessages and processURI(uri,method,version); Rust uses tx.messages(). Source-only archive includes clients, fixed inputs, client lock, scripts, screened raw/normalized records and reports; excludes binaries, source checkout, target and caches. records/endpoint-afterf0.txt and rust-build-afterf0.txt retain exact build command/endpoint and output. records/environment-afterf0-allowlist.txt contains only versions/build flags and revision. Original reference provenance is in REPORT.md. Current normalization script includes afterf0 records; historical comparison scripts remain available.

Only finite local benign ordinary fruit pass/log fixtures. No network traffic, intervention calls, instrumentation, credentials, corpus, security tests or Safety work. Limits: no independent verification, body/response phases, optional-component rebuild matrix, audit sinks, arbitrary grammar or general compatibility proof. Physical files preserved under /tmp/t2151-pairs for the remainder of this workspace lifetime; durable archive permits exact-byte restoration after filesystem reset.
