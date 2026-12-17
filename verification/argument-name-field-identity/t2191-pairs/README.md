# T-2191 participating designer measurements

Author-support evidence measured by agent-5185, NOT independent verification.
BEFORE Rust: 9a624f131735533602e60ee528c828c48e6fbc0a, actual T-2191 workspace.base, clean disposable shared clone.
Original counterexample read directly from public PR #1061 full discussion, comment 7797267038, three total items and no next page. public.conf/public.tsv reproduce its four rules and positive/negative inputs verbatim. altered.conf uses distinct kumquat labels and IDs, combined-name/literal/missing-filter controls, repeated labels, fresh nonmatching labels, empty/absent source, and repeat after no-match isolation.

Both independently compiled source clients read exactly the same physical .conf/.tsv files under /tmp/t2191-pairs. No traffic or interventions. C++ calls processURI(uri,method,version), then public request-header/body processing, and reads tx.m_rulesMessages. Rust calls public request processing and tx.messages(). Snapshots p1,p2 are cumulative: repeated p1 messages at p2 are not new matches. Raw records retain ordered rule ID, message, data (hex encoding). compare.py losslessly decodes those fields, preserving order and duplicates; no semantic field is removed. Native stderr additionally contains original default error logs (variable timestamp/unique ID retained raw); those are not paired against absent Rust sink.

## Actual BEFORE findings
Public case: six cumulative records per engine; ordered rule IDs/messages identical; three differing retained observations, bare GET and POST MATCHED_VAR_NAME omit original key in Rust. Literal :guava agrees. Negative request emits no messages.
Altered case: 62 cumulative records per engine, ordered IDs/messages identical; 12 differing retained observations, all bare GET/POST attribution omitting :kumquat. Combined ARGS_NAMES, literal names, missing-filter and method/URI controls agree in measured records. Repeat/fresh transactions discriminate from values-only lookalikes; empty and absent GET transactions emit URI control only. This is a finite ordinary example comparison, not universal compatibility.
Rust-only host projection assertions compare all three name families against effective ordinary argument keys, and pass for every prepared transaction. Explicit sources and repeated keys are recorded separately, before and after preparation; explicit-host observations have NO native parity claim. Existing combined explicit-source multiplicity is not altered or classified here.

Build and all runs exit 0. Rust before dev example build used --locked; no project tests, Clippy, formatting, safety or dependency-admission validation performed by this measurement.
Native pkg-config and runtime identify 3.0.17. Installed shared library hash equals supplied build library. Source check compared 1455 release source/header/parser files with archive bytes, no differences. Archive hash matches Appendix A. environment.txt records only allowlisted versions, paths, compiler flags and hashes; no process environment captured.
No product modifications: only disposable clone example and scratch source/input/report files.

## Reproduce
Use supplied image and source checkout at named endpoint; copy client.rs into crates/modsec/examples/paired2191.rs in a disposable source checkout.
  cargo build --locked -p modsec --example paired2191
  c++ -std=c++17 client.cpp -o /tmp/t2191-native $(pkg-config --cflags --libs modsecurity)
For each configuration public and altered:
  target/debug/examples/paired2191 /tmp/t2191-pairs/CONFIG.conf /tmp/t2191-pairs/CONFIG.tsv
  /tmp/t2191-native /tmp/t2191-pairs/CONFIG.conf /tmp/t2191-pairs/CONFIG.tsv
Capture stdout as CONFIG.ENDPOINT.raw and stderr separately. Run python3 compare.py.
Preserve these physical inputs unchanged for AFTER. make_inputs.py documents construction; do not regenerate between paired endpoints.

## Limits
No corpus/scenario/security testing, network, instrumentation, interventions, response phases, audit sink pairing, malformed inputs, persistent collections, other body processors, exhaustive metadata or byte-boundary claim. Native numeric phase statuses (1 observed) and Rust Ok(Continue) are distinct public types, not identical return representations. Host readback has no native pairing here. Matching message data is observed evidence, not inferred internal candidate traversal.

## Actual AFTER findings (agent-5185)
AFTER exact Rust checkpoint a15928e75d5b7f06b2380602e0db68aa63f142c0, clean detached shared clone /tmp/t2191-after. Only addition is unchanged client.rs copied to examples/paired2191.rs; no tracked production changes. Earlier requested e8577950ba96e0b22017492e4c3c9e5a216ea787 is its parent, not the measured endpoint.
Public AFTER: 6 cumulative messages, zero differences. Altered AFTER: 62 cumulative messages, zero differences. All ordered IDs/messages/data equal native. BEFORE differences were respectively 3 and 12 retained cumulative observations. Recompiled native rerun retained messages equal original native messages exactly; both raw/stderr runs retained. Rust host projection assertions pass; explicit host readback is NOT native-paired. All four AFTER invocations exit 0. Finite ordinary examples only, NOT universal compatibility or independent verification.
Build: cargo build --locked -p modsec --example paired2191 (dev), succeeded from /tmp/t2191-after. Initial wrong-cwd /tmp invocation failed (Cargo.toml absent), retained as rust-after-wrong-cwd.log; corrected build log retained. Native compile succeeded. No project tests, Clippy, formatting or safety work performed by this measurement. Build success and observed equality are distinct assertions.
Persistence limitation: environment replacement removed original /tmp files between turns. Restored my own immutable BEFORE artifact 1ef08019-50d6-4d22-826e-6c28cb1ed6d2, archive SHA256 b1a76d309e0c67ae64767acdf273db1a5d272fb4db1865ca09c4b7f78ac70ceb. All six inputs.sha256 entries passed before/after execution. Both AFTER clients used the same restored physical fixtures. No regenerated/substituted inputs, but original inode continuity cannot be claimed.
Reproduce AFTER using README commands at named exact checkpoint. Capture Rust as CONFIG.after.raw, native repeat as CONFIG.native-after.raw; compare.py compares Rust AFTER with preserved original native records. Fresh native repeat record equality was separately asserted; native-after.normalized.json preserves those records. No binaries included.
