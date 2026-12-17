# Exact integrated-head paired author remeasurement

2026-12-17. Rust source 2b9d25a4842e7742d176bca685a71d556e4d616e (requested PR #1031 checkpoint). Participating designer evidence, NOT independent verification. Task fork b23289e6502afcd9ecd9aa56220e2dfe5964bd8d remains the historical BEFORE origin; current main was not substituted as BEFORE.

## Measured result

Two separately rebuilt local source clients/runs, each with asserted exact detached source HEAD, locked Cargo dev build, fresh isolated target, and native C++ source compiled against installed unmodified pkg-config/runtime v3.0.17. Both consumers read identical physical rules and input paths within each run; no fixture generation. Original cross-turn physical files were unavailable: all inputs copied byte-for-byte from committed inspectable evidence at verification/gaps/DYNAMIC-INITCOL-RESOURCE-MACRO-001/evidence/t2104-current. No archived executable used. This preserves bytes, NOT cross-turn inode identity. Seven input hashes in each directory verified before/after.

* header-evidence: five configurations (bare/prefix/mixed/literal/TX), twelve ordered separate transactions each. 60/60 ordered message arrays agree and 60/60 connection/header/body success pairs agree. Includes quince/fig reversed repeated order, mixed header-name case, absent/empty and empty-first/last. Both engines load all five configs.
* t2104-clear-evidence: five configurations, fourteen ordered separate transactions each. 70/70 ordered message arrays and 70/70 phase success pairs agree. Missing and explicitly empty writes/read/clear persist correctly through following transactions; repeated pear/empty-last and mixed selector case included. Nonempty/literal/TX controls agree. Both engines load all five configs.
* Both freshly measured native records and both freshly measured Rust records are byte-identical to their respective preserved previous AFTER records. No new observable differences in these 130 measured transactions. Assertion outcomes separately: comparator scripts exit 0. Historical BEFORE mismatch assertions in the imported header comparator refer only to historical files, not this head.

## Reproduction

From extracted root, with a local repository containing the exact SHA:

    cd header-evidence
    bash reproduce.sh /workspace 2b9d25a4842e7742d176bca685a71d556e4d616e after > build-current.txt 2>&1
    python3 compare-after.py
    sha256sum -c exact-head-input.sha256
    cd ../t2104-clear-evidence
    bash reproduce.sh /workspace 2b9d25a4842e7742d176bca685a71d556e4d616e clear-after > build-current.txt 2>&1
    python3 compare-after.py
    sha256sum -c exact-head-input.sha256

Build-current.txt files prove the exact checkout and separately successful builds. VERSIONS.txt contains only allowlisted version/build/path facts. Clients, configs, inputs, raw TSV, normalized JSON and comparisons are inspectable text. Older reports/build records remain historical and are superseded for exact-head findings by THIS report. No compiled executables, target directories or caches are included.

## Projection and limitations

Ordered native tx.m_rulesMessages and Rust tx.messages() compare rule ID/message/logdata, not merely status. Native return 1 maps to Rust Ok(Continue) only for connection/header/body success comparison. Native processURI(uri,method,version) and header-add raw results have no separate equivalent Rust API and are retained, NOT equated to Rust Request construction. Native explicit loopback connection versus Rust default connection, load count versus Rust OK, and Rust-only KEY getter are non-comparable details. No nondeterministic field rewrite or transaction merging. See per-directory historical reports for original counterexample provenance and scope.

No product changes, commits, instrumentation, intervention calls, network traffic, real policies, credentials, security or Safety work. Build and comparator checks only: no product test suite, Clippy, formatting, coverage or independent acceptance claimed. Finite fruit pass/log request-stage measurements do not prove full compatibility, expiry, all stores or all empty-key operations.
