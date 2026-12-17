# T-2245 participating Designer paired BEFORE evidence
Author evidence, not independent review/verification. No product edits.
Measured actual task workspace.base: abf35202bc2eca5561250d2e1a66e056caae4e34.
A local disposable source checkout was cloned from /workspace and detached at that exact SHA.
Installed reference is unmodified v3.0.17, public runtime version recorded in each raw file.

## Inputs and observables
Six configurations, 11 fresh ordered transactions each, rules loaded once per configuration/engine.
Two rule texts reconstruct actual public #1068 comment 7799549577 (full body retained).
The original disclosed repeated POST body is transaction 0, repeated fresh at transaction 10:
crate_red=APRICOT&crate_red=&crate_red=GUAVA&other=PEACH.
Other transactions reverse differing values, repeat legitimate identical values, remove the empty member,
use each single success, misses, explicit empty, absent member, and empty body.
Altered fixtures use basket_blue, PLUM/LYCHEE/FIG and changed IDs/URI; ordinary GET counterparts protect #1059.
Both compiled clients read the SAME physical conf/TSV. before/summary.json records SHA256, device and inode
and asserts unchanged identity across each native/Rust pair. Keep fixtures intact for AFTER; do not rerun fixtures.py.
All synthetic requests HTTP/1.1 with Host fruit.invalid, form content type and actual body byte length.
Connection/URI/native returns and Rust public Result/Outcome are raw records, not falsely equated integer semantics.
Headers, body, logging stages are called, and only newly emitted messages are recorded each stage.
Native uses processURI(uri,method,"1.1"), m_rulesMessages; Rust tx.messages().
No intervention calls, traffic, instrumentation, suites, corpus, credentials, response data or persistence.
Normalization OBS retains transaction ordinal, stage, ordered rule ID/message/logdata verbatim.
RAW retains public message debug/log representation. Native log timestamps/transaction IDs/prose are
not normalized into equality claims; there is no cross-record ID join. Only OBS streams are compared.
Host body/TX readback is not used; all state is observed through later ordinary rules.

## BEFORE findings
All final six fixture loads and executions succeed, 66 transactions per engine.
Whole ordered streams agree in query_capture (53 rows) and query_ordinary (71 rows).
Four POST streams differ: public_capture_then_count (22 rows each), public_literal (40),
form_capture (53), form_ordinary (71).
Original public capture transaction 0 native witness:
seed-GUAVA-APRICOT|APRICOT|APRICOT|3|ARGS_POST:regex(^crate_)
Rust:
seed-APRICOT-APRICOT|APRICOT|APRICOT|3|ARGS_POST:regex(^crate_)
Original ordinary witness native 2|seed-GUAVA-APRICOT|, Rust 2|seed-APRICOT-GUAVA|.
Renamed PLUM/LYCHEE and reverse-value cases discriminate order/repeated capture effects too;
differences persist into logging phase witness. Equal-value duplicates, single positives, misses,
explicit-empty/absent and fresh-transaction controls agree. Each successful candidate rule emits
one retained message, not one message per success. Counts/names, TX.0/TX.1 readback do not erase effect differences.
Explicit empty has single+empty-member+name events; absent has absent event, no empty/member-name event.
Assertions: run.py records equality predicates; False is observed incompatibility, not process failure.
No universal behavior, pattern captures, chains, multiMatch, mixed-method or unsupported syntax claims.

## Reproduction
From preserved /tmp/t2245-pair:
git clone --shared --no-checkout /workspace before
git -C before checkout --detach abf35202bc2eca5561250d2e1a66e056caae4e34
cp evidence/client.rs before/crates/modsec/examples/t2245_pair.rs
cargo build --locked -p modsec --example t2245_pair --manifest-path before/Cargo.toml
c++ -std=c++17 evidence/native.cpp -o bin/native $(pkg-config --cflags --libs modsecurity)
python evidence/run.py before before/target/debug/examples/t2245_pair
Use absolute Rust executable path when invoking runner (actual commands.jsonl has exact executed argv).
For an independent restore, use retained fixture bytes, not regenerated engine-specific rules.
A different restore cannot claim original physical inode continuity; within-pair identity assertion still applies.

## Exact production checkpoint AFTERff
At `ffcc9f3b2ddd84c1b9ae3671e0ce60998495c7f3`, the participating Designer rebuilt both source clients and reran the same six fixtures, 66 fresh transactions per engine. All six complete ordered OBS streams compare equal (53/71/22/40/53/71 records); comparison assertions verify input hashes against BEFORE and native BEFORE/AFTER stability. The public capture transaction 0 and reversed-value transaction 1 agree, as do ordinary POST and GET controls, duplicate positives, empty/absent/miss and fresh transaction controls. See `AFTERff.md`, `comparisonff.json`, `afterff/`, `versionsff.txt` and `compare_ff.py`. This is author-team evidence, not independent review; it covers only these fixed inputs. Restored input files were physically shared by each pair and checked within-run; original cross-turn inode continuity is not claimed. Exact source-only archive SHA-256: `89ee89b062bf3691c3af2996f1f8a5e6e228eddb952c757a4efef0a1053c8b14`.

## Check ledger and limitation
BEFORE Rust source build --locked: passed. Native source build: passed. Not -D warnings claim.
No unit/integration tests, Clippy, formatting, workspace suite, Safety or dependency-admission audit run.
This bounded behavior comparison does not replace author's tests or independent evidence.
Initial adapter attempt wrote invalid empty @streq parameter: both engines rejected all four altered
fixtures. Retained separately under initial-adapter-failure, not counted as a completed behavior comparison.
Changed test control to valid @rx ^$ before final measurement. Original two public fixtures unchanged.
Initial rejected fixture source can be reconstructed by replacing @rx ^$ with @streq <space> in final fixtures.py.
No findings from those rejected fixture streams are used as execution evidence.
