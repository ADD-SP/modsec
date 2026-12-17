# T-2244 paired public-interface measurements

Participating Designer agent-5312, author-side evidence, **not independent verification**. BEFORE base: `abf35202bc2eca5561250d2e1a66e056caae4e34` (actual task workspace.base). AFTER requested production checkpoint: `877c71b7df17bc7d7e4254c94670c0f56417d925`, verified as local Git HEAD; clean `git archive` export, no product edits. Only addition in disposable export: the unchanged public Rust client as `crates/modsec/examples/t2244_pair.rs`. Primary workspace untouched. See REPORT.md for original BEFORE measurements/provenance, including full public #1070 comment #7799699638 source provenance.

## Physical-file limitation

Original physical files did **not** survive resumed workspace lifecycle. Prior note disclosed this; this resumed turn again found `/tmp/t2244-pairs` absent. Restored source artifact `114dc5fd-73d1-4abf-904b-eb59ff4442a1`, archive SHA256 `82f0e0bfac049537072e84f4342c7d00c39bed21ebe9e7257cf79e145cb28183`. No fixture regeneration. All 20 recorded config/input hashes match BEFORE (restoration-provenance.json). AFTER native and Rust sequentially open the **same restored physical files**, with hash/device/inode unchanged during both reads (raw-after/summary.json). Original-to-AFTER inode continuity cannot be claimed. All source/input bytes are preserved; cross-turn physical preservation requirement was not achieved by this disposable workspace.

## Measured findings

Ten configurations, 105 paired transactions at each endpoint. Both engines accept all configurations, all clients exit zero. Freshly source-compiled installed native runtime is v3.0.17; all ten ordered normalized native records exactly match BEFORE. No new BEFORE measurements substituted for archived measurements.

| config | exact ordered OBS equality BEFORE | AFTER | AFTER native/Rust event count |
|---|---:|---:|---:|
| altered_literal | 6/12 | 6/12 | 59/59 |
| altered_lower | 2/12 | 3/12 | 60/60 |
| altered_mixed | 2/12 | 3/12 | 60/60 |
| altered_upper | 2/12 | 3/12 | 60/60 |
| counts_numeric | 12/13 | 13/13 | 54/54 |
| literal_plain | 12/13 | 12/13 | 46/46 |
| prefix_plain | 5/13 | 5/13 | 47/47 |
| public_literal | 6/6 | 6/6 | 10/10 |
| public_msg | 6/6 | 6/6 | 10/10 |
| public_plain | 6/6 | 6/6 | 8/8 |
| total | 59/105 | 63/105 | |

Original `/pantry?Crate_64=PERSIMMON&Reserve=PERSIMMON`, prefix_plain transaction 8: BEFORE Rust omitted rule 223603 and later witness was `0|empty|empty`; AFTER it emits 223603 and later `1|PERSIMMON|ARGS_GET:/^crate_/`. Native emits `ARGS_GET:Crate_64|PERSIMMON` and later `1|PERSIMMON|ARGS_GET:Crate_64`. Selection/hit/value repaired; selected-name metadata remains different. Full prefix OBS equality therefore still 5/13, not a compatibility pass.

Same original transaction, counts_numeric: native later `1|1|1`; Rust BEFORE `1|0|1`, AFTER `1|1|1`. All 13 numeric count transactions now exactly equal, including count selector metadata.

Altered QUINCE/PLUM controls with lower/upper/mixed selector spellings: AFTER ordered rule identities, message, value, hit count, numeric count, two-field witness, later TX value/count all agree when ONLY selected value-name metadata fields are excluded. This explicitly limited comparison is 12/12 per configuration (BEFORE lower 3/12, mixed 2/12, upper 3/12). Full OBS comparisons still differ as table shows. Duplicate-name positive transactions and reversed positive/negative values included. Literal and all original public DAMSON records are unchanged in Rust across endpoints.

## Assertions versus compatibility

AFTER analyze.py: 155/155 original known-answer/control assertions pass, as BEFORE; these check method/URI discriminators, fresh misses/repeated final transaction, native hit/count matrix and original public equality. paired_analysis.py adds 40/40 assertions: native stability, zero exits, restored hashes, AFTER limited altered comparisons, numeric exact equality and unchanged literal/public Rust observations. They are **not** 195 complete compatibility passes. Raw full Rust tx.messages() Debug/native public m_rulesMessages and log() output, load/phase returns, stdout/stderr remain in raw-before/raw-after; normalized OBS preserve transaction, invoked phase, rule ID, message and logdata in order. No deterministic name field is normalized away in full OBS. See REPORT.md for normalization limits.

## Build/check tracking and reproduction

AFTER C++17 public client build with pkg-config modsecurity succeeded (native-after-build.log). AFTER `cargo build --locked -p modsec --example t2244_pair` succeeded (rust-after-build.log). Public measurements and both analysis scripts succeeded. Build configuration is default debug, no warning-denial override. No product unit/workspace tests, Clippy, formatting, Safety or performance checks claimed here; product author owns them. Only allowlisted compiler/library versions/build flags/platform/source hashes are recorded in environment-after.txt/after-source-hashes.txt; no full environment or credentials.

From a checkout containing requested SHA, with this evidence extracted at ROOT:

```sh
ROOT=/tmp/t2244-pairs
mkdir -p "$ROOT/src-after"
git archive 877c71b7df17bc7d7e4254c94670c0f56417d925 | tar -x -C "$ROOT/src-after"
cp "$ROOT/client.rs" "$ROOT/src-after/crates/modsec/examples/t2244_pair.rs"
c++ -std=c++17 "$ROOT/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$ROOT/native"
(cd "$ROOT/src-after"; CARGO_TARGET_DIR="$ROOT/target-after" cargo build --locked -p modsec --example t2244_pair)
python3 "$ROOT/run.py" after "$ROOT/target-after/debug/examples/t2244_pair"
python3 "$ROOT/analyze.py" after
python3 "$ROOT/paired_analysis.py"
```

Do not regenerate retained fixtures. Source-only archive excludes binaries, build directories and exported product source; exact product commit is above. No instrumentation, intervention calls, traffic, corpus, scenarios, policies, credentials or security research. Scope is ordinary fixed synthetic query fields/pass-log only. No added ARGS_GET_NAMES or explicit (?-i) measurements: preserved BEFORE fixtures do not exercise them. No count @rx, mixed update ordering, unsupported patterns, capture, responses or phase-5 coverage. Complete audit/error sink and intervention semantics unmeasured. Remaining selected-name metadata differences must not be closed by these case-selection findings.
