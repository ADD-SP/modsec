# T-2238 author paired evidence: corrected production checkpoint

Participating Engineering Designer measurements, NOT independent verification, review, approval or Safety evidence. This report covers only author-requested `d1fbfc5d49279e3edab75a8c2f41598b391c96c6`; AFTER.md covers older f7d79e9 only. Product untouched. No implementation commits, instrumentation, intervention calls, traffic, security research, corpus or official suites. Fixed finite synthetic fruit pass/log inputs only.

## Provenance and physical-file limitation

BEFORE actual task fork: `7d86a62ff85ae688d389ff7f2fa8720cda1e6959` (reconfirmed get_task.workspace.base). New Rust source was cloned --no-hardlinks to `/tmp/T2238-after-d1`, detached at exactly d1fbfc5d49279e3edab75a8c2f41598b391c96c6, status empty before adding only public consumer example. Exact measured endpoint recorded in results/after-d1/revision.txt. Build uses locked dependencies, debug profile, RUSTFLAGS=-D warnings; versions-d1.txt records nonsensitive allowlist. No full environment dump.

Again `/tmp/T2238-pairs` did not survive turn transition. Restored source-only combined artifact `8a711da5-2664-4480-84f0-be93599109b2`, SHA256 `1eacc937bfca861739c8b363034ac8f63becfad7e7dd6542ca6971ec5b1b745c`, without regenerating fixtures. Every input size/hash matches original BEFORE inventory. New restored physical inputs remained identical throughout this measurement (input-inventory-restored-d1.json and preservation-d1.log). Literal cross-turn physical inode continuity is NOT established; this requirement could not be met by disposable workspace persistence. Comparison is byte-identical input provenance, not a claim of original physical files surviving.

Per concrete request, ran ONLY Rust AFTER; reused native and BEFORE records, did not reexecute native. All110 historical raw result files including stderr are byte-identical to restored archive (check-d1.py). Native was previously compiled from client.cpp against installed unmodified ModSecurity v3.0.17 using pkg-config; version/runtime and source archive hashes are in BEFORE.md, AFTER.md and versions*.txt. Historical native and Rust clients consumed the same physical rules then; current Rust consumes byte-identical restored files now. Both clients use public interfaces, native processURI(uri,method,"1.1") and tx.m_rulesMessages; Rust tx.messages(). No production library linkage to native.

## Measurements and assertions

180 ordered transactions,12 configurations,900 cumulative phase-call snapshots per main endpoint; scalar separately3 transactions,15 snapshots. Not random or independent acceptance counts.

| Configuration | BEFORE /75 | f7 /75 | d1 /75 |
|---|---:|---:|---:|
| public_mixed |40|60|75|
| public_mixed_nocapture |40|75|75|
| reverse |40|60|75|
| reverse_nocapture |40|75|75|
| reduced |40|75|75|
| named |75|75|75|
| named_nocapture |75|75|75|
| multi |60|60|60|
| altered |65|65|75|
| altered_reverse |65|65|75|
| altered_nocapture |65|75|75|
| target_added |55|55|55|
| Total /900 |660|815|865|

All10 in-scope ordinary configurations now agree750/750 snapshots. Zero newly unequal versus either BEFORE or f7. Scalar fixture15/15 agrees at all endpoints. Adapter known-answer/method/URI/status assertions, miss/empty/absent controls, fresh transaction independence, ordinary retained fruit message multiplicity<=1 pass independently for both sides. All load and stage-return adapter checks pass; native numeric returns vs Rust Continue recorded separately, not conflated with exact return equality. Ordered normalized observations include retained IDs/messages/logdata and later-phase witnesses, not only final TX counts.

Distinct query `parcel=Persimmon&parcel=Rambutan`, method Mulberry:
- Normal selector: both n3, path seed/Rambutan/Persimmon/Mulberry, pairs start[1:Rambutan][2:Persimmon][3:Mulberry], final capture Mulberry, one retained fruit event.
- Reversed selector: both n3, path seed/Mulberry/Rambutan/Persimmon, corresponding pairs, final capture Persimmon, one retained fruit event.
- Altered Sapodilla/Tamarind/Ugli and reversed-selector versions also agree on ordered captures/effects and retained witnesses. Equal-repeat/no-capture/reduced controls agree, not just the originally disclosed distinct-order example.

Remaining35 unequal snapshots are existing multiMatch15 and target-added20, NOT claimed repaired. All normalized Rust records in those two configurations are exactly unchanged versus BEFORE (asserted). Full differences remain in comparison-summary.json and normalized-after-d1.json. Thus scoped ordinary repair agrees in these measurements, NOT full engine compatibility.

## Reproduction / checks

Extract archive and do not rerun make.py. Fresh checkout at exact d1 commit:

```sh
bash reproduce.sh /path/to/disposable/d1-checkout d1fbfc5d49279e3edab75a8c2f41598b391c96c6 after-d1
python3 compare.py before after after-d1
python3 check-scalar.py before after after-d1
python3 screen.py
```

To independently remeasure native against same extracted physical inputs, `bash run-native.sh` recompiles original public native client and runs existing files. This was NOT repeated in this d1 measurement. Preservation checker is run-specific; its inode checks are not expected to pass after another extraction. It expects original archive at /tmp/pairs.tar.gz for historical raw-file byte check.

Build: Rust public consumer cargo build --locked -p modsec --example t2238_pairs, RUSTFLAGS=-D warnings, PASS (24.78s; results/after-d1/build-rust.log). Executions and control/scalar/preservation assertions PASS; behavior comparison deliberately enumerates remaining differences, not compatibility assertion. Tests, Clippy, formatting NOT run; no inference from successful build. Author owns product tests/docs. No production changes or git commits made.

Same limitations as BEFORE.md/AFTER.md: cumulative snapshots, finite fixed scope, no phase4 witness (response body access off), audit/error-sink equality not established, no arbitrary selector families/chains, concurrent or persistent-state evidence. Public examples and full cited bodies remain preserved. This is participating author evidence only.
