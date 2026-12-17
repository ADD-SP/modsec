# T-2305 combined BEFORE / production AFTER author evidence

Measured by agent-5449, participating Engineering Designer. **Not independent review, independent §5.1 evidence, or a merge decision.** No production edits, implementation commits, safety work or instrumentation.

## Endpoint provenance

- BEFORE Rust: actual task `get_task.workspace.base` `0bbfc0947bb4e63380303825fe3de875236be4b3`, previously measured in a clean detached disposable checkout; original report, logs and raw outputs retained under `before/` and `REPORT.md`.
- Production AFTER Rust: author-requested exact checkpoint `310a2d8089064cf3ad6893f50b26690f8c23d183`. Created clean detached `/tmp/t2305-after` from accessible Git objects. Script asserted exact HEAD and empty status before installing the temporary public-API client. HEAD recorded in `after/endpoint.txt`. Client removed after execution; final scratch Git status empty. Moving primary/default HEAD was not used as the endpoint.
- Native reference is **reused original BEFORE measurement**, not a newly run native AFTER: installed unmodified public v3.0.17 via `pkg-config modsecurity`, public `m_rulesMessages` and `processURI(uri,"GET","1.1")`. All five `after/*.native.tsv` are byte-exact copies of `before/*.native.tsv`; never attribute these as fresh executions. No instrumentation or archived binary was run.

## Physical input identity and limitation

The earlier turn's `/tmp` files did not survive task reassignment. Restored durable source-only artifact `1c4e5f37-a239-485f-9fa6-8dbc38132df5` (SHA256 `0ef90cb37ae1f200077284dc95b5725847666f695e9f32716945710ef23692bb`) to `/tmp`; **all six restored fixture hashes and sizes verified against original `input-hashes.txt` before AFTER**. No fixture regeneration, edits or similar replacement rules. `after/input-identity-before.txt` records current device/inode, hashes and sizes; `after/input-identity-after.txt` verifies unchanged content after execution. Original historical inode continuity across turns cannot be claimed. The exact same physical restored rule and transaction files remain in `/tmp/t2305-pairs/fixtures`; native source and Rust source both read these shared file paths, rather than embedded/copied equivalent rule strings. Native observations were obtained earlier from byte-identical fixtures; this is content continuity, not uninterrupted inode continuity or fresh native consumption of the restored files.

Original full public #1091 comment7802410229 retained in `public-comment.txt`, SHA256 `8ee7b8f8fbaedaacdd6b7e77096228fd52d61d0e374b0cd68d8b7b1712f40b00`; prior read covered discussion to `next_offset=null`. Rechecked three lines in `public-lines.txt` are exact substrings of that body. `case-reduction.conf` preserves those directive bytes plus explicit `SecRuleEngine On`. Exact public URI `/orchard?CRATE=apricot` retained. Historical complete file bytes were unspecified; no unsupported historical-byte claim.

## Observations

Both endpoints accept every final configuration. Ten ordinary fixed synthetic transactions in each of five configurations, phases1–5; 250 cumulative message snapshots per endpoint, **not** 250 distinct random tests.

| Configuration | BEFORE equal snapshots | AFTER equal snapshots |
|---|---:|---:|
| exact public case-reduction |25/50|50/50|
| changed-label bare ByMsg |25/50|50/50|
| changed-label quoted ByMsg |25/50|50/50|
| message-selector nonmatch |50/50|50/50|
| separate ByTag control |20/50|20/50|
| total |145/250|220/250|

AFTER public uppercase ordered messages phase1: `(86230, LoQuAt, ARGS_GET:CRATE)`, then `(86231, uppercase-member, empty logdata)`, now equal to native. BEFORE Rust had only86230 with `ARGS_GET:crate`. Raw lossless hex TSV and decoded ordered records retained.

For altered labels and mixed physical `CrAtE`, later TX readout and phase2 witness87304 now agree. Lowercase positive, nonmatch, original-only, both original/addition hits, reversed input order, duplicate added values, plural originals and fresh transaction controls agree in both bare and quoted ByMsg configurations. Native and Rust execute two actions for the duplicate case; later87305 exposes count/trace beyond the single retained87302 message. Original plural values remain distinct from last scalar match. Message-selector nonmatch is still50/50. ByTag Rust raw output is byte-identical BEFORE/AFTER; its separate previously observed discrepancy remains20/50, not fixed and not attributed as regression here.

AFTER31 explicit assertions passed, including complete equality of the public, bare and quoted snapshots; BEFORE30 passed including assertion of the old discrepancy. These assertion results are distinct from observable equality. `after/comparison.json`, `after/normalized.json` and `after/assertions.txt` are the measured records; native/Rust return representations are retained separately, not falsely equated. Normalization only decodes hex, preserving message index/order, ruleID, message, logdata, tags and transaction/phase association. No nondeterministic fields removed.

## Commands and checks

Run on disposable exact-checkpoint source checkout:

```sh
bash /path/to/t2305-pairs/run-production-after.sh /path/to/disposable-checkout
```

This rebuilds the retained Rust public API client with `cargo build --locked -p modsec --example t2305_pair`, executes all fixed shared files, reuses clearly labelled native BEFORE records and runs analysis. Build passed (dev, unoptimized+debuginfo), client stderr empty for every configuration; analysis31 assertions passed. Versions/allowlisted source tar and installed-library hashes in `after/versions.txt` match original `versions.txt`. No full environment, credentials or caches collected. Only source, inputs, commands, logs and measurements archived; no binaries.

To independently rebuild both clients on a new clean endpoint, original `run.sh CHECKOUT SHA OUTPUT` compiles C++ with `g++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity)` and Rust from source; this full-pair command was **not rerun** for production AFTER. Do not run `prepare.py` for reproduction; retained fixtures already exist. Original preparation and public-byte verification remain documented there.

No production unit/integration tests, full workspace, Clippy, rustfmt or intervention example were run in this AFTER measurement; their status is not inferred from successful client build. Author owns those distinct checks. Prior scratch-prototype checks are not production AFTER checks.

## Scope / omissions

Fixed ordinary literal named ARGS_GET value targets, pass/log actions and host-visible ordered message/TX readouts only. No corpus, scenarios, traffic, security/vulnerability research, interventions, credentials, instrumentation, safety claim or production libmodsecurity. No new semantics for ByTag, scalar TX replay, RESOURCE, NAMES, chains, captures or syntax admission. No error/audit sink equivalence, bodies, concurrency, persistent state, full official-suite or general compatibility claim. Rust/native phase returns differ in representation and are retained without asserting equality. Original §2.1 intervention regression not executed here; no substitute claimed.

## Exact PR #1108 checkpoint remeasurement

Author requested exact PR head `310a2d8089064cf3ad6893f50b26690f8c23d183`. On this turn rebuilt the Rust public client from source and executed all preserved fixtures on that exact clean detached disposable checkout. All five Rust raw TSVs are byte-identical to prior production checkpoint cba5f8c (retained under `after-cba5f8c/`); all five native TSVs remain byte-exact original BEFORE records. Build passed; 31 assertions passed; 200/200 scoped ByMsg snapshots agree, and separate ByTag remains20/50. Final disposable Git status empty; exact HEAD printed and saved in `after/endpoint.txt`. No production test, Clippy, formatting or independent-review claim.

Earlier /tmp contents again did not survive reassignment. Restored artifact f7d542e8-be82-4065-8461-cefe0cef3157, SHA256688fab82b0ad3d8779aee3389c7db944bc5ed3887057bcdea9e5bff6876b71df; verified all six original fixture hashes before execution. Original BEFORE observations, endpoint and public-comment provenance unchanged; not remeasured. Historical physical inode continuity remains unavailable. Restoration is explicitly content continuity. Current restored files remain at `/tmp/t2305-pairs/fixtures`; do not regenerate.

Current commands: `git worktree add --detach /tmp/t2305-after 310a2d8089064cf3ad6893f50b26690f8c23d183`; `bash /tmp/t2305-pairs/run-production-after.sh /tmp/t2305-after`. Reproduction script asserts clean checkout and exact revision. Runtime identity recompiled from retained version.cpp, and allowlisted versions freshly collected; byte-identical to original versions.txt. Exact output at `after/versions.txt`. No full environment dump. Run `bash run.sh CHECKOUT SHA OUTPUT` only when a new full paired measurement is intended; that was not done here.

## Review follow-up: fresh native execution

The original measurements above explicitly used a reused native reference. After review identified that as a missing paired observation, the author separately compiled the source-only native runner and freshly executed installed v3.0.17 against the exact shared physical fixture files. Raw ordered results, per-run stderr, compile/run commands, hashes and equality reproduction are preserved in `AFTER-NATIVE-REFRESH.md` and `after-native-refresh/`. This follow-up does not replace or mislabel the earlier run; it adds the previously missing fresh native execution. It found each fresh native output byte-equal to its prior reference. See that report for endpoint provenance and limitations.
