# Exact-head author remeasurement

Measured AFTER Rust checkpoint: 83fb8449942f44e56044c61c276ba83b3d28b330.
Participating designer evidence, NOT independent verification.

Rebuilt both unchanged public clients in a fresh disposable detached local source clone with asserted exact HEAD, locked Cargo dependencies and isolated target. Installed unmodified native v3.0.17 was linked using pkg-config. Both clients read the same physical five rule files and inputs.tsv/cases.txt within this run. Prior turn physical files were unavailable: restored byte-exact archive 183b2ee0-79c7-45e0-ac88-8931780d9a54; no cross-turn inode continuity is claimed. Original seven hashes match the restored inputs. No fixture regeneration or product changes.

All five configurations load; all 70 ordered public message arrays agree, and all 70 connection/header/body phase-success pairs agree. The comparator assertions pass. Newly measured Rust and native raw records are each byte-identical to their preserved previous AFTER records. Missing, explicitly empty and repeated pear/empty-last bare/mixed selectors clear successfully and subsequent reads report label-absent. Nonempty, prefix, literal and TX controls agree. BEFORE clear-failure checkpoint 9830a400 had 58/70 equal arrays and 64/70 phase-success pairs; original task-fork comparison is separate, not relabeled here.

Reproduce from an extracted disposable evidence directory:

    bash reproduce.sh /workspace 83fb8449942f44e56044c61c276ba83b3d28b330 clear-after > build-current.txt 2>&1
    python3 compare-after.py
    cmp native-previous.raw.tsv native.raw.tsv
    cmp rust-previous-after.raw.tsv rust-clear-after.raw.tsv
    sha256sum -c restored-current-input.sha256

Build and comparator separately succeeded. build-current.txt and versions-current.txt are current; earlier build/version records remain historical. No product test suite, Clippy, formatting, coverage or Safety run claimed. REPORT.md describes raw methods, normalization and non-comparability: load counts versus Rust OK, native processURI and header-add versus Rust Request construction, default versus explicit connection inputs, and Rust-only KEY reads are not equated. Messages compare ordered rule ID/text/logdata; phase mapping only compares native 1 with Rust Ok(Continue). Public raw return records remain intact. No intervention calls, instrumentation, traffic, credentials, real data or security work. Results cover only these finite fruit pass/log inputs.
