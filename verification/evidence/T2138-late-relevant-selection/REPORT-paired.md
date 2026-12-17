# T2138 participating Designer: measured BEFORE/AFTER

Author evidence, NOT independent verification, safety evidence or acceptance.

## Exact endpoints and physical-input provenance

Actual task workspace.base and disposable BEFORE HEAD: `713dbad0855feb7da2ac977645851fe366d9b4f7`.
Disposable AFTER HEAD: `bab3ce0fafdbdb1401060e7facf59a99b73656f6` (requested production checkpoint, including selection refresh).
Both source checkouts were clean Git clones at those exact detached commits before adding only the source client example in scratch. Product `/workspace` untouched; no implementation commit, native modification or instrumentation.

Original BEFORE source-only archive was restored from artifact bd883654-6c6a-4011-a847-428abe057fac, SHA256 5d63732af60e547d11c2b8ca927ea528217960e3033a5cdf082830c6c3ab7b28. **Original /tmp physical files did not survive turn restart.** Therefore this report does not claim inode continuity with prior turn. Restored byte-identical hash-bound configs and inputs were not regenerated; BOTH BEFORE and native were measured again this turn, followed by AFTER on these same actual physical files. No engine-specific input copies, edits or rule rewriting. inputs-before.sha256 checks all four configs and inputs.tsv; inputs-paired.sha256 and physical-inputs.txt record the final preserved files. Native physical files are newly measured this turn, not archived output reused as a fresh run.

Public PR #1038 comment 7794206114 was fetched in full again via read_discussion this turn, next_offset null. The full prior saved body remains public-1038-7794206114.txt. Quince is a documented **reconstruction**, not original byte-identical unavailable rules. REPORT-before.md explains origins, new controls, prior adapter failures and bounded procedure; its old statement AFTER pending is superseded here.

## Actual observations

RelevantOnly, calls 1/2/3:

| identity | native cumulative physical records | BEFORE selected Rust view | AFTER selected Rust view |
|---|---|---|---|
| quince-a | 0/1/2 | false/false/false | false/true/true |
| quince-d (fresh) | 0/1/2 | false/false/false | false/true/true |
| peach-e (third-call threshold) | 0/0/1 | false/false/false | false/false/true |
| guava-c, mango-g | 1/2/3 | true/true/true | true/true/true |
| miss-b, pear-f, absent-h | 0/0/0 | false/false/false | false/false/false |

Quince ordered message lengths remain 0/2/4 and expanded data 2 then 3 on both public interfaces. Peach remains 0/0/1, last expanded count=3. Rust audit_decision now changes with its accessible selected view. On selects all eight transactions on every call; native emits 1/2/3 records while Rust exposes one retained view per inspection, not three delivered records. Off and absent directive select nothing on both. Rust does not create the configured sink. No file-delivery equivalence is asserted.

96/96 AFTER opt-in snapshots have selected-view presence equal to native cumulative physical presence. This is presence parity ONLY, not emission-count parity. Physical per-call deltas, record identity, H message contents and order remain separately stored in normalized-paired.json. Raw cumulative files preserve distinct physical records.

96/96 AFTER opt-in messages/results equal BEFORE opt-in, and 96/96 default snapshots are exactly unchanged. 64/64 AFTER premature opt-in calls return typed State errors; 192/192 readback/identity stability checks true. Rust TX readback unchanged. Native counts are observed only via expanded messages when rules log, NOT inferred silent-state getters. Native phase return is 1; Rust Ok(Continue), no interpretation as equivalent HTTP status.

84/96 opt-in public-message snapshots match. The 12 pear log,noauditlog snapshots STILL differ: native public tx.m_rulesMessages is empty but its server-error output logs pear; Rust tx.messages() retains 1/2/3 pear messages. This existing independent projection difference is not hidden, not attributed to selection refresh, and not repaired or broadened here. Under RelevantOnly pear is unselected on both. Complete log/framing parity is not claimed.

## Source reproduction

Restore evidence as /tmp/late2138/evidence in supplied image. Create bin directory. Clean-clone project into /tmp/late2138/before at exact BEFORE SHA and /tmp/late2138/after at exact AFTER SHA. Copy probe.rs to each disposable clone's crates/modsec/examples/late_probe.rs only. Never run make_inputs.py between measurements. Then:

```
mkdir -p /tmp/late2138/bin
(cd /tmp/late2138/evidence && sha256sum -c inputs-before.sha256)
bash /tmp/late2138/evidence/run-before.sh
bash /tmp/late2138/evidence/run-after.sh
python3 /tmp/late2138/evidence/compare-paired.py > /tmp/late2138/evidence/summary-paired.txt
(cd /tmp/late2138/before; CARGO_TARGET_DIR=/tmp/late2138/target cargo test --locked -p modsec --test repeated_logging)
(cd /tmp/late2138/after; CARGO_TARGET_DIR=/tmp/late2138/target-after cargo test --locked -p modsec --test repeated_logging)
```

Native compiled from native.cpp via pkg-config, uses public processURI(uri,method,version), processLogging and tx.m_rulesMessages. Rust compiled from probe.rs uses public tx.messages(), re_evaluate_logging(), audit_decision(), finalized_audit_record(), typed errors and TX getters. Both read the same shared physical configs and inputs, modes Off/On/RelevantOnly/Absent, eight fresh ordered transactions each, three logging calls. Rust default is separate legacy control, not a native lifecycle assertion.

Important adapter correction this turn: initial AFTER build reused stale BEFORE Cargo artifacts when both checkouts had just been created and shared one target dir. Its output was invalid and discarded. run-after.sh now uses DISTINCT target-after; actual corrected build compiled modsec and dependencies afresh (13.73 seconds), and only corrected outputs are retained as AFTER. invalid-reused-build-after.log documents the rejected no-recompile attempt. Do not share target directories across these freshly checked-out simultaneous versions.

## Checks tracked separately

- Native build: g++ C++17 -Wall -Wextra -Werror, pkg-config modsecurity; passed, fresh current turn.
- BEFORE Rust build: cargo build --locked -p modsec --example late_probe; dev debug, exact BEFORE; passed, fresh current turn.
- AFTER Rust build: same command, separate target-after, exact AFTER; passed, fresh current turn.
- BEFORE targeted tests: cargo test --locked -p modsec --test repeated_logging, exact BEFORE; 3 passed, 0 failed, 0 filtered (test-before-repeated_logging.log).
- AFTER targeted tests: same command, exact AFTER; 4 passed, 0 failed, 0 filtered.
- Comparison assertions: compare-paired.py passed on corrected actual measured outputs; summary-paired.txt and normalized-paired.json separate observations from assertions.
- Clippy, formatting, workspace, coverage, advisories/licenses, performance and safety: not run or claimed; no product/dependency changes. Build does not claim -D warnings production admission.

versions-paired.txt records only allowlisted compiler/toolchain/pkg-config versions, compile flags, endpoints, source/tarball and lock hashes and explicitly configured TZ=UTC0 LC_ALL=C. Native runtime VERSION records identify unmodified installed 3.0.17. Native provenance validates supplied metadata/source hashes, not independent native binary/source rebuild proof. No full environment or credential/cache details collected.

Scope limited to fixed ordinary synthetic fruit pass/log/setvar, supplied identities, no submitted bodies, response202, local disposable native sink, no interventions, traffic, scenarios/corpus, policy data, credentials, security research, instrumentation, broad concurrency/error/sink-retry/format/lifecycle behavior or general compatibility proof. The typed early-call boundary is the only error path here. Exact two-source endpoints and listed observed inputs only. Permanent regression and publication remain implementer's responsibility.
