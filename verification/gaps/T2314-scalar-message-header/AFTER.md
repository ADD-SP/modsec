# T2314 combined author-participating paired evidence

This is participating Designer evidence, NOT independent review, verification, safety evidence or acceptance. Product source was not edited. The scratch Rust client is copied into a detached disposable checkout only.

## Endpoints and result

BEFORE: actual task workspace.base c41bda30222d195c86e58476e6587fd3bf2c23b8, measured previously by this Designer; original raw records and REPORT.md retained without relabeling.
AFTER: author-requested production/test checkpoint e9b25847e0df39ad12a125cb754cdf0c10dde01a, verified by git rev-parse HEAD in the detached disposable /tmp/t2314-after checkout; endpoint receipt in after/endpoint.txt.

Same 8 configurations and ordered 11 transactions per configuration. Native v3.0.17 accepts 8/8 both times. Rust BEFORE accepts 4/8 and rejects all four exact-selector bare/quoted literal header additions (typed Unsupported). Rust AFTER accepts 8/8. AFTER ordered public rule-message snapshots match native in all 440 observations (8 configurations x 11 transactions x 5 phases), with zero differing snapshots; all 940 behavior-characterization assertions pass. This is not a claim of general engine compatibility. Before had 220 comparable snapshots and 708 passing assertions; rejected loads did not execute transactions or count as passes.

On AFTER, original-only, added-only, neither, both, repeated header hit/miss in both orders, two hits, actual lowercase/uppercase labels, missing/other/empty fields, message mismatch and fresh transaction controls all exhibit the native counts, ordered matched-variable trace, final retained message context, later TX action and phase2 readback. Both alternate scalar seed labels are preserved. Raw API returns are retained separately, not asserted numerically equal across APIs; the expected native return 1 and Rust Ok(Continue) were checked. Public snapshots compare rule IDs, message and logdata, not invisible internal state. Native setup returns are retained but not part of normalized message equality. No intervention API called.

## Physical input continuity disclosure

The prior turn's /tmp directory did NOT survive the turn workspace reset. Consequently cross-turn same-inode continuity is unavailable and is NOT claimed. BEFORE source-only archive c0bf75b2-8ecd-4931-951a-ba77ffa22155 was downloaded and verified by the artifact service (SHA256 f473e96fdab81bb77204af813e46ef92b3fb57727cb48aaa9050230f7a07f289), then restored at /tmp/t2314-pair. Every fixture byte hash was verified against the original BEFORE receipt: after/restored-input-verification.txt. BEFORE and AFTER physical-file receipts are retained and distinguish this limitation.

To preserve actual physical sharing for the current measurement, both native and Rust clients were compiled anew from preserved source and executed on the SAME restored physical fixture files. Current before/after hashes and device/inode receipt are in after/. Native AFTER raw .native.out records are byte-identical to all eight native BEFORE records, checked individually in after/native-replay-comparison.json. compare.py uses native BEFORE records; this exact replay equality makes the reported comparisons also valid for native AFTER without modifying the original comparison program. No old executable was archived or used.

## Reproduction commands

From this directory (in a clean local source checkout at the exact AFTER SHA):

```sh
git worktree add --detach /tmp/t2314-after e9b25847e0df39ad12a125cb754cdf0c10dde01a
sha256sum -c before/inputs-before.sha256
g++ -std=c++17 src/native.cpp $(pkg-config --cflags --libs modsecurity) -o native
bash run.sh /tmp/t2314-after "$PWD/after-reproduced"
python3 compare.py "$PWD/after-reproduced"
```

The absolute input-hash receipt assumes extraction at /tmp/t2314-pair; otherwise adjust only its path prefixes. Both clients always read the same fixtures/ paths via run.sh. The same commands on BEFORE SHA reproduce the previously observed four Rust load rejections. run.sh uses cargo build --locked -p modsec --example t2314_pair. All ordinary fruit inputs, source clients, comparison program, raw observations and normalized decoded observations are included. No network traffic, corpus, interventions, instrumentation or security research.

## Separate check records

- Native source compile: g++ command above, AFTER installed reference, passed.
- Rust source build: cargo build --locked -p modsec --example t2314_pair, AFTER SHA, dev configuration, passed; log in after/rust-build.log. No production edits; test client added only in disposable checkout.
- Current fixture hash invariance and restored-byte identity: passed.
- Installed reference/version allowlist: after/versions.txt byte-identical to original versions.txt (rustc/cargo/g++ versions, pkg-config modsecurity flags/version, release tarball/library hashes, OS architecture). Runtime whoAmI output preserved in .native.err.
- Native replay raw comparison: passed 8/8.
- Comparison and behavioral assertions: 440 equal paired snapshots, 940 assertions, zero failures.
- Crate/workspace tests, Clippy, formatting, coverage: NOT run by this Designer; author owns product checks. No reuse claim for other revisions.

Public-source provenance, unspecified historical header-counterexample bytes, normalization and finite-scope limitations remain as in REPORT.md. There is no original complete public fenced header reproducer to claim byte-for-byte historical reproduction. No direct/indirect unsafe or safety claim. This report covers only the fixed finite ordinary pass/log inputs included, not arbitrary header selectors or all host-visible sinks. Source artifacts intentionally exclude executables, Cargo build targets, caches and process environment.
