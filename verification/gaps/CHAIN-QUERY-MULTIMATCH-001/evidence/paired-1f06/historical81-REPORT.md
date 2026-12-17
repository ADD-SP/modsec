# T-2135 integrated checkpoint participating paired AFTER

Measured exact Rust AFTER 81dd0ba33d3d72ff23f397740e67e6f0f03ff9f4.
Actual fork BEFORE 713dbad0855feb7da2ac977645851fe366d9b4f7.
Participating Designer evidence, NOT independent review or verification.
No primary source edits. Clean detached disposable clone from requested checkpoint;
only public-client example added there. Fresh locked dev build with -D warnings.

Restored exact fixture/input/client bytes from source-only artifact
b629642d-f7e7-46d4-a267-e0f4df31790c, SHA256
f92d1e97b556e527cb9dfcdd2bdbc9ebc0b06f7ed150044643826b433bb272f1.
Historical BEFORE observations reused unchanged, not newly measured.
Native unmodified installed v3.0.17 client recompiled and measured anew.
Both clients used SAME physical /tmp/pairs/evidence/fixtures/*.conf and inputs.txt.
No cross-turn inode continuity claimed. Original public counterexample rules were
unavailable: these remain the previously disclosed reconstructed fixtures.

## Findings

11 configurations x 18 transactions = 198 observations on each side.
Starter ordered message agreement improves 38/90 BEFORE to 90/90 AFTER.
Total agreement 81/198 BEFORE to 133/198 AFTER; zero formerly agreeing rows regress.
198/198 adapter stage-success and URI/method/response known-answer assertions pass.
Native raw TSV agrees byte-for-byte with prior native reference for all 11 fixtures.
Distinct interior remains OPEN: 65/108 disagree, NOT a passing capability.
All raw TSV, stderr, comparison.json, inputs and public clients retained.

Missing/open/closed late gate Guava: native and AFTER log parent 213501 twice,
at n1 child0 captureGuava then n2 child0 captureguava; late/body/logging show
n2 child1, path seed>Guava>guava, ordered RHS pairs start[seed/Guava][seed>Guava/guava].
BEFORE missing/closed omit parent logs and end n1 child1; open logs once after child.
Controls include repeated label, unchanged transform, missing label, failed child,
no_multi, and interior variants. See exact ordered records in current-summary.txt.
Interior open Guava witness explicitly retained in current-assertions.txt:
native emits outer starter ID 213503 with blank text twice, not interior ID 213501;
Rust lacks these messages and retains differing path/capture observations.
No claim of complete compatibility or that the interior gap is fixed.

## Separate checks and reproduction

Executed: bash /tmp/pairs/measure-after.sh /workspace /tmp/paired81
Then python3 /tmp/pairs/assert-current.py.
Build Rust PASS: RUSTFLAGS='-D warnings' cargo build --locked
 --manifest-path /tmp/paired81/source/Cargo.toml -p modsec --example probe2135.
Build C++ PASS: g++ -std=c++17 -Wall -Wextra evidence/client.cpp
 $(pkg-config --cflags --libs modsecurity) -o /tmp/paired81/native.
Measurement/comparison PASS within stated scope. Current log/version/hash files
record compiler versions, linked native library and source archive hash.
Cargo unit/integration tests, Clippy and formatting NOT RUN: not requested for
this exact-checkpoint paired measurement; prior prototype checks are separate.
Reproduce AFTER/native: bash measure-after.sh /workspace /tmp/fresh-paired81
then python3 assert-current.py. Full paired remeasurement (requires both Git
objects): bash reproduce.sh /workspace /tmp/fresh-full-pair.
No archived executables, process environment, credentials, traffic, instrumentation,
or interventions. Prior reports in this bundle are explicitly historical.

This report supersedes historical52-REPORT.md only for current AFTER/native observations. Historical BEFORE remains reused unchanged. Tests/Clippy/fmt were not rerun. Exact inherited identity/formatting provenance is a separate author claim, not inferred from paired observations.

Current measurement exit: 0; assertion exit: 0. Historical BEFORE reused. No primary/additional checkout edits or PR actions. No other tests, Clippy or formatting run. Current endpoint asserted on mount and clone.
