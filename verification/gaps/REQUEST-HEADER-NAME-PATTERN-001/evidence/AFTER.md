# Combined participating-author BEFORE/AFTER evidence
Measured by agent-5455; not independent verification, review, Safety or acceptance.

## Endpoints and preservation
BEFORE: actual T-2307 workspace.base 1e40bc75ac8961c8f5174e39a0794acd00ea228a.
AFTER: requested production checkpoint 661ff79eadb50c431a0f528d0658332af70f39b3.
Verified clean disposable local clone /tmp/t2307-after HEAD equals that checkpoint.
Product tracked files untouched; only untracked client example added to clone.
See REPORT.md for original BEFORE findings, public provenance and exact projection.

Important preservation limitation: the turn environment reset removed prior /tmp
physical files. Restored the BEFORE source-only archive
12012b28-4683-4f1b-8432-a747cd945fc1, SHA256
2a17281f9727ef64c0598eacae5408126670bc02591b748bf07b0119ed56610f.
All eleven original manifest.json hashes verified: zero differences. setup.py was
NOT rerun. Physical inode continuity across turns is NOT claimed. Both AFTER
clients consumed the same restored physical rules.conf and inputs.tsv files.
AFTER native recompiled from unchanged source; its raw stdout is byte-identical
to archived BEFORE native raw stdout in all three variants. Native stderr remains
separate because generated transaction IDs differ. No instrumentation or changes
to installed native library. Native runtime reports v3.0.17 (Linux).

## Actual results and assertions
Three accepted configurations; nine fresh transactions each, one reused ruleset.
27/27 Rust connection and phase1 results Continue; 27/27 native connection/URI/
phase1 results 1. These are API-specific raw returns, not intervention queries.
Native rule load return 19; Rust accepted. Rust final public TX trace is seed
27/27 (final no-match reset). C++ public messages expose the intermediate traces;
no private C++ collection readout is used or claimed.

| Ordered retained message comparison | BEFORE | AFTER |
| --- | ---: | ---: |
| Controls identical | 27/27 | 27/27 |
| Selected messages and trace snapshots identical | 6/27 | 15/27 |
| Complete ordered messages identical | 6/27 | 15/27 |

All positive, reverse, negative, absent, fresh rows now agree in nested, flat and
altered variants. The negative row is value-negative, not name-negative: selected
NAMES still match on both engines, and this is expected from actual native data.

Twelve remaining differences: asymmetric, asymmetric-reverse, samecase,
samecase-reverse in each variant. They are not marked passing merely because
loading, counts or phase returns agree. The new selection executes, but ordered
value effects and/or last retained name differ. Example nested asymmetric:

- Native 780205: REQUEST_HEADERS:x-salak=feijoa;
  780244: seed/REQUEST_HEADERS:X-Salak:salak/REQUEST_HEADERS:x-salak:feijoa.
- Rust 780205: REQUEST_HEADERS:X-Salak=salak;
  780244: seed/REQUEST_HEADERS:x-salak:feijoa/REQUEST_HEADERS:X-Salak:salak.
- Native 780207: REQUEST_HEADERS_NAMES:x-salak=x-salak.
- Rust 780207: REQUEST_HEADERS_NAMES:X-Salak=x-salak.
- Both 780246: seed/REQUEST_HEADERS_NAMES:X-Salak:x-salak/REQUEST_HEADERS_NAMES:x-salak:x-salak.

Same-case rows retain the opposite final value and reversed value trace; NAMES
are identical there. Altered Durian/Rambutan/Pear labels reproduce the same
family. All exact ordered records are in comparison.json and normalized JSON;
raw stdout/stderr retained. compare.py performs equality of parsed rule ID,
message and logdata with original sequence; it does not erase case/order/value
or treat missing logs as matching. Native-after raw equality is recorded in
checks-after.json. No claim about the internal root cause or required algorithm.

## Commands and scope
See reproduce-after.sh. Measured build: CARGO_TARGET_DIR=/workspace/target cargo
build --locked -p modsec --example t2307_pair --manifest-path
/tmp/t2307-after/Cargo.toml. Exit 0. Native c++ -std=c++17 with pkg-config
modsecurity flags exit 0. Build logs and allowlisted environment-after.txt kept.
Run native and Rust client with each identical variant root; stdout/stderr saved
as native-after and rust-after files. compare.py also preserves BEFORE records.
No product test, Clippy or formatting commands run; not represented as covered.
No build artifacts/executables in archive. No product edits or commits.

Limitations from REPORT.md still apply: finite local ordinary pass/log/setvar
inputs only; request-phase projection, not full public response/mixed example.
No general compatibility, independent verification or safety claim. No network,
interventions, private API, instrumentation, corpus, or failure-inducing work.
Original §2.1 disruptive example is intentionally outside this assignment.

## Later exact source endpoint `7ae2dc3370978aef3d25a5dcff2f13ff674617d0`

Designer archive artifact `fcb2298e-1222-4396-8fba-9c04fd15b52c`, SHA-256
`f367070faf57412396c292748dee91b769c59d9cbd0029b471774293e22ae78b`, is
preserved unchanged at `paired-after-7ae2dc3370978aef3d25a5dcff2f13ff674617d0/`.
Its endpoint report asserts a clean exact source checkout, reuses—not reruns—the
BEFORE measurements, and retains source-built clients, shared physical rule/input
files, raw ordered outputs, normalized results, commands, versions, and limits.
Reported comparison: three configs x nine transactions; 27/27 controls and 27/27
complete ordered retained-message equality, and 27/27 selected-context equality.
The 12 differences reported at the earlier endpoint are absent in this measured
endpoint and remain historical findings for that earlier SHA only. See endpoint
`REPORT.md`, `pairs/REPORT.md`, `comparison.json`, and raw records. Response and
mixed-selector execution are not covered; this finite result is not general parity.

Current checkpoint `ae98a1de141cf79db9b396b20b403a7d584ff167` restores a permanent
REQUEST_HEADERS_NAMES order regression test only; production source is unchanged
from the Designer-measured endpoint above. The test passed at this checkpoint.
This commit changes only tests and evidence documentation after the measured
production endpoint; the Designer result applies to unchanged production source.
No paired rerun is needed for these test/docs-only updates. Earlier 14fec52c and
403d0fd6 reports are distinct endpoints, not substitutes. Keep provenance separate.
