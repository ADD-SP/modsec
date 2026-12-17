# T2138 participating-author paired BEFORE (not independent)

Actual task workspace.base and clean disposable local source clone HEAD:
`713dbad0855feb7da2ac977645851fe366d9b4f7`. Product checkout `/workspace` untouched.
Public PR #1038 comment 7794206114 fetched in full via read_discussion (next_offset null), saved alongside this report. The PATCH /crate/quince?tray=4, X-Harvest quince, IDs 96304/96305 two-threshold-message discriminator reconstructs that public report; it is NOT the unavailable original byte-identical rule fixture. Silent increment ID 96303 and surrounding config are reconstructed. Fresh quince, guava immediate, rambutan miss, third-call peach threshold, pear log/noauditlog, mango log/auditlog, absent-header controls are measured new variants.

## Observed behavior, not expected-test inference

Four shared physical complete configurations: On, RelevantOnly, Off, and absent SecAuditEngine. Each pair reads the same config pathname and same inputs.tsv, without per-engine rewriting. Eight ordered fresh supplied-identity transactions per mode; three logging calls each. Native invokes processLogging three times. Rust repeat invokes process_logging then re_evaluate_logging twice; Rust default invokes process_logging three times. No intervention getter or traffic; ordinary pass/log/setvar only.

RelevantOnly quince: ordered native and Rust repeat messages have lengths 0/2/4, expanded count=2 then count=3. Native actual cumulative physical records associated with quince-a are 0/1/2; Rust finalized_audit_record presence is false/false/false and audit_decision Some(false) throughout. Fresh quince-d independently repeats. New peach threshold emits no message on calls 1/2 then fruit peach count=3 on call 3: native physical records 0/0/1, Rust finalized view absent throughout. Thus original late-selection discrepancy is actually reproduced, including a third-call boundary variant.

On emits native 1/2/3 physical records for each transaction including misses; Rust has selected retained view from first call. Off and absent engine directive emit no native physical records and expose no Rust selected view even for mango auditlog. RelevantOnly immediate guava and mango have physical 1/2/3 and Rust selected view throughout. Miss/absent header and pear no-audit remain physically silent under RelevantOnly.

84/84 ordinary ordered message snapshots match between public containers. Extra pear log,noauditlog differs on all 12 snapshots: native tx.m_rulesMessages is empty, but original native server-error output actually contains fruit pear each invocation; Rust tx.messages() retains 1/2/3 pear records. This is a separate public-container projection difference, NOT evidence of an unmatched native rule, a regression attributed to this fix, or a request to broaden the production task. On physical records have empty H for pear. All observed native phase calls return integer 1 (not interpreted as HTTP status or no-intervention proof). Rust phase calls return Ok(Continue).

Rust TX readback shows quince 1/2/3, peach 1/2/3, guava 1/2/3. Native public expanded logdata observes only counts at actual logged matches (quince 2,3; peach 3; guava 1,2,3); no native TX getter or internal instrumentation is used. Do not infer silent native values as measured getters.

Native snapshots preserve cumulative physical records across transactions. Normalizer selects only completed A/Z records by exact supplied identity, retains their order and H ID/message/data, and asserts the latest emitted H equals the native public message projection. It does not compare time, framing randomness, exact format, or engine wording. No identity merging. Rust retained views do not imply file delivery; no sink is created by Rust (asserted after each run). Native physical cumulative count and per-call delta are separate from Rust selected-view presence; no automatic-delivery parity claimed.

96/96 legacy Rust snapshots remain equal to their first call; 64/64 pre-finalization re_evaluate_logging calls return typed State errors; 192/192 readback/identity stability checks pass. These are adapter assertions over actual results, not engine acceptance claims. Fresh transactions after other fruit show state isolation. No additional hostile/error-policy inputs.

## Reproduction

In supplied image, restore evidence to `/tmp/late2138/evidence` and create `/tmp/late2138/bin`. Clean-clone project into `/tmp/late2138/before` at the exact SHA above (e.g. git clone --shared --no-checkout /workspace /tmp/late2138/before; git -C ... checkout --detach SHA). Copy `probe.rs` to that disposable clone's `crates/modsec/examples/late_probe.rs`. Do not copy into production. Then:

```
bash /tmp/late2138/evidence/run-before.sh
python3 /tmp/late2138/evidence/normalize.py > /tmp/late2138/evidence/summary-before.txt
(cd /tmp/late2138/before; CARGO_TARGET_DIR=/tmp/late2138/target cargo test --locked -p modsec --test repeated_logging)
```

Configs/inputs already present; make_inputs.py documents initial construction, but DO NOT rerun it between BEFORE and AFTER: same actual physical files are preserved. inputs-before.sha256 binds them. run-before.sh writes only this isolated disposable tree/sink and compiles both clients freshly from source, no archived executable. Source-only archive includes raw outputs, native snapshots, normalization, provenance and build/test logs, no binaries/cache/full environment.

## Checks and limitations

C++17 -Wall -Wextra -Werror compilation passed. Locked Rust example build passed. `cargo test --locked -p modsec --test repeated_logging` passed 3 tests, zero filtered, on base SHA. No workspace/Clippy/fmt/coverage/Miri/performance/advisory/license result claimed; no dependency or product changes. Native pkg-config and runtime identify 3.0.17 and linked /usr/local/lib/libmodsecurity.so.3. Required tarball hash matches; transaction.cc source hash recorded. This checks supplied installation provenance, NOT a native rebuild or binary/source reproducibility proof. Only explicit versions, allowed paths, selected component config, lock/input hashes, TZ=UTC0 LC_ALL=C collected; no complete environment.

Initial adapter compilation failed because tuple headers were used instead of Header; fixed before measurement. Initial common configuration explicitly specifying SecAuditLogFormat Native was accepted by native but rejected by Rust at load; omitted this unsupported directive from BOTH engines' final shared configs, relying on native default format. Diagnostic output retained; this unrelated loading gap is not hidden or counted as a successful paired execution. First normalizer run discovered pear projection difference and was changed to report it, not to discard the case. Final bounded comparisons report actual difference and only assert the 84 matching ordinary snapshots. No product edits, native changes or instrumentation.

This is author evidence from participating Designer, not independent §5.1 or §6.4 work. Limited fixed ordinary fruit examples, local finite processing, supplied identities, no submitted bodies, response 202, listed modes. No corpus, suites, scenarios, network, security research, credentials, real destinations, concurrency, sink failure/retry, unsafe/FFI verification, general lifecycle or format parity. AFTER pending exact production checkpoint source access at report creation; same inputs preserved for it.
