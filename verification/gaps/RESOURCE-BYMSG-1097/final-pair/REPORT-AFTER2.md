# T-2302 participating Designer final paired measurement

Author-participating evidence, NOT independent verification. No product edits, instrumentation, intervention calls, security work, network traffic, or production commits.

## Exact endpoints

BEFORE actual task workspace.base: `3e04e6f60abf89b8cf7824055f16b93b424ac3d4`.
Previous AFTER: `b2ea7d3dbde5ea082158e2f2ad1cdcb103b29375`; its failures remain preserved in REPORT-COMBINED.md and old raw files.
Requested new AFTER: `3f2ccfd8ced2b8da61b9e128235cb8e406c04dd3`, verified by after2-origin.txt. Local disposable source checkout initially clean. Only scratch example client added to disposable checkout, no product source edits. Rust client built from preserved client.rs with `cargo build -p modsec --example t2302_pairs --locked` (exit 0). Native public C++ client rebuilt from preserved native.cpp, `c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o native` (exit 0), installed unmodified pkg-config 3.0.17. No archived executable used. Allowlisted versions in versions-after2.txt. Product tests, Clippy, formatting, and regression ownership remain author-side, not claimed here.

## Inputs and continuity

Runtime reset removed prior /tmp physical files again. Restored exact source-only combined artifact e0dd5ee9-6034-46db-860d-b695a43e22b4, SHA256 62ac213f84e73f758f37e09a6127648306794290fdb83667cbb3707831c840a0. No fixture regeneration. Original inputs.sha256 verifies all fixture/input bytes before and after. Both new Rust and native processes read the SAME restored physical rule files and TSV. Device/inode records unchanged during this run (input-inodes-after2-before/after.txt). Cannot claim cross-turn inode continuity. Native rerun establishes new runtime provenance and is exactly equal to original native BEFORE records for every configuration, including ordered messages and phase returns.

## Actual findings

All seven configurations accept on both endpoints; 56 ordered transactions, 112 Rust phase calls all Ok(Continue), 224 native connection/URI/header/body returns all 1. All 156 ordered public message records match native in rule ID, phase, message and logdata. No normalization substitutions: parser merely splits tab records, retains order and transaction label. Native return codes and Rust typed returns are recorded separately, not asserted byte-identical.

Both previous observable failures are absent on this new endpoint within these inputs: qualified selected/unbound RESOURCE names now agree with native, and both original and added candidates replay actions so later TX.hits is 2 (original/addition individually 1). All 28 explicit witness assertions pass across quoted, bare, phase2, and altered-label forms. Header-only, inexact selector case, missing label, changed fruit and fresh transaction ordering controls also agree. Seven load/parity records and full raw differences (none) appear in after2-observations-assertions.json; raw/rust-after2-* and raw/native-after2-* are unmodified ordered outputs. Older failing assertions are retained as historical evidence, not current failures.

## Reproduction

Use REPRODUCE.md replacing AFTER SHA with new endpoint above, disposable checkout name after2 and raw prefixes rust-after2-/native-after2-. Build clients from source. From fixture root, for each fixtures/*.conf invoke `./native "$f" fixtures/inputs.tsv` and `after2/target/debug/examples/t2302_pairs "$f" fixtures/inputs.tsv`, save stdout/stderr under those prefixes. Run `python3 compare.py >comparison-after2.txt` then `python3 summarize_after2.py >comparison-after2-explicit.txt`. Verify sha256sum -c inputs.sha256 and inode records. Aggregate normalized.json includes all historical and current records; after2-observations-assertions.json is authoritative for new AFTER. REPORT-BEFORE.md retains public prose reconstruction disclosure: no exact historical public fenced diagnostic bytes were specified. No original §2.1 intervention example executed by Designer; author owns that regression.

Scope only these finite synthetic fruit pass/log inputs through public interfaces, phases 1/2, named single RESOURCE additions. No broad compatibility, independent acceptance, Gap closure, safety conclusion or unrelated namespace coverage is claimed.
