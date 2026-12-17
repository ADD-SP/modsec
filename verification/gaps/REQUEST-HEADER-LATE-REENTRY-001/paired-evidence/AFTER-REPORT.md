# T-2144 combined paired author evidence

Participating Designer evidence, NOT independent review. BEFORE report and raw records are retained unchanged in REPORT.md and raw/before. BEFORE actual task workspace.base: 763d7dc245c96f0c47c5d949d7848ad4d4161c1e. AFTER exact production checkpoint: be216394c2ea57ff9b0c9f2d295951617a68106a. Detached disposable source checkout /tmp/headerpairs2144/after; primary /workspace unmodified and clean.

## Physical continuity limitation

The turn containing BEFORE ended with files in /tmp/headerpairs2144, but that directory was absent on this AFTER turn (ENOENT). Exact original physical file continuity cannot be claimed or recovered. We restored prior screened source-only archive 7ec1be34-aa12-4b9c-9d82-430809134151, archive SHA256 fae597fda988224091dd4e39d3d13cdf1c3973f10aa6eb8d625bbbe943af280f. All three fixture files and inputs.tsv verify against the BEFORE SHA256 manifest. AFTER native and Rust open the SAME restored physical files, not copied/similar rules. These are byte-identical restored BEFORE inputs, not the original inodes. As already documented, historical public #1041 files themselves were never available: reconstructed public sequence is measured, not a byte-exact historical recovery. Public item #7794562056 remains in public-comment.txt. Engineer and Driver were notified of the physical-continuity limitation before measurement.

## Execution and findings

Source native client rebuilt through installed pkg-config modsecurity (3.0.17); Rust source client rebuilt from exact production commit with cargo build --locked -p modsec --example headerpairs2144. Native source unchanged. Only Rust client adaptation: late_headers1/2 in opt mode call re_evaluate_request_headers_after_logging instead of process_request_headers. Existing logging opt-in remains unchanged. Default client behavior unchanged. rust.rs and rust-after.rs preserve both source versions.

All 36 AFTER invocations exit zero (3 fixed fruit configs x normal/early/late/twice schedules x native/default/opt), four fresh synthetic transactions each. Both sides accept all configs. Every native phase return is 1; Rust returns Ok(Continue). Returns are observations, not equivalent match assertions. No interventions, sinks, instrumentation, traffic, or safety work.

384/384 paired cumulative snapshots in Rust opt mode have identical ordered MSG records to native (ID, message, logdata, version, revision, tags). Across both Rust schemes 705/768 snapshots equal, 63 different: ALL remaining differences are deliberate default lifecycle controls. Normal and early opt observations remain equal. Public quince late opt now retains [96431,96432] -> [96431,96432,96431] -> [96431,96432,96431,96432]. Loquat phase1-only opt now retains [96435] -> [96435,96435], audit Off. Twice calls append twice, not replace historical messages. All native and Rust-default deterministic normalized observations equal their BEFORE observations; default still does not re-evaluate late headers.

Counter opt: public Rust tx_get returns Ok(Some([49])), Ok(Some([50])), Ok(Some([51])) for first/late/twice evaluation respectively (ASCII 1/2/3); fresh quince transactions reset independently. Native rule-message logdata witnesses matching increments: old count=1 metadata stays unchanged, new header count=2/3 and subsequent phase5 count=2/3. Native TX collection is NOT directly read through private internals. Damson misses remain empty for public/counter configs; known config retains ordinary method/URI witnesses. Version fruit-v1, revision 2 and fruit tag preserve order and historical expansion.

Actual observations versus assertions: compare.py after checks returns, normal/early opt records and native witnesses. assert-after.py then checks ALL opt snapshots, unchanged native/default records and Rust counter values. Both pass. On the earlier 6700b88c measurement a first supplemental counter assertion mistakenly expected Some(...) rather than actual API's Ok(Some(...)); corrected client-side assertion only, preserving original measured raw files; rerun passes without rerunning or changing product. The original comparison check already passed. No behavioral failures found in measured opt-in scope.

Counts are cumulative snapshots, NOT independent cases/random counts or proof of full compatibility. Native stderr is preserved, not generally equated; comparison normalization parses explicit STEP/MSG fields only, preserving their data/order. URI setup has no separate Rust stage and is retained native-only. No full metadata/audit selection/output equivalence claimed. Additional limitations remain as in REPORT.md. No missing-state/error-path calls added beyond the finite provided schedules.

## Reproduction and separate checks

From this artifact directory:
  bash reproduce.sh /workspace /tmp/headerpairs2144-before-reproduction
  bash reproduce-after.sh /workspace /tmp/headerpairs2144-after-reproduction

Source repository must contain both exact commits. Each script asserts checkout HEAD, verifies fixture hashes, compiles source clients, executes run.py and comparison. AFTER additionally runs assert-after.py. All clients read shared physical fixtures in this directory. Never execute archived binaries: none are included.

AFTER C++ source build: PASS (-std=c++17 -Wall -Wextra -Werror; after-native-build.log).
AFTER Rust source build: PASS (stable, --locked, dev; after-build.log).
AFTER finite execution: PASS (after-runs.json includes commands and exits).
AFTER comparison assertions: PASS (after-summary.json and after-assertions.txt).
Product tests/Clippy/formatting: NOT RUN by this Designer, no claim.
Allowlisted versions/settings/library/lock hashes: after-versions.txt; prior environment: versions.txt.
Installed library hash and release archive hash equal BEFORE. Runtime whoAmI remains in raw native output. No independent native rebuild/full library provenance proof. No full environment dump, credentials, binaries, caches, product source or native output files outside local temporary directory are archived.

## Exact-checkpoint follow-up measurement (current request)

This archive supersedes b5a9a30e-ff6c-4e53-b04e-e5ef94127e40 (which measured 021755f1c7af0ac4cd52847161eb715c6c4c1fa9). On this turn /tmp/headerpairs2144 was again absent. Restored that screened source-only archive (SHA256 b8c72995ff11e69489a9b7e5feaa64fa7bea29a7b588e922461019880af6aeff); verified fixtures and inputs against original BEFORE manifest. Cross-turn physical continuity is unavailable; within this measurement native and Rust consumed the exact same restored physical files. Historical reconstruction limitations remain unchanged. No BEFORE execution was rerun.

Actually rebuilt BOTH source clients and reran the finite 36 invocations at exact requested production checkpoint be216394c2ea57ff9b0c9f2d295951617a68106a, not merely relabeled earlier results. Detached disposable checkout HEAD asserted by reproduce-after.sh and run.py; after-endpoint.txt records actual SHA. New raw/after records, normalized comparison, build logs, assertions and allowlisted version/hash records replace prior AFTER records; retained BEFORE records are unchanged.

Command: bash /tmp/headerpairs2144/reproduce-after.sh /workspace /tmp/headerpairs2144/after > /tmp/headerpairs2144/exact-after-execution.txt 2>&1

Builds, execution and scoped assertions passed. Separately reran python3 assert-after.py into after-assertions.txt; passed. No product tests/Clippy/formatting were run or claimed by Designer. Primary product remains untouched and clean. No claim of independent verification. Installed release library is the unmodified public-interface reference; it was not rebuilt here and its provenance limits above apply.
