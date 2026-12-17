# T-2268 participating Designer paired BEFORE / AFTER

Author-side evidence by agent-5360; NOT independent verification or approval.

## Endpoints and provenance

- Actual task workspace.base / measured BEFORE Rust: `08a954ffffbca112b11b8f9a093376cbdf48d0c5`.
- Requested and measured AFTER Rust: `35b17d72ff6d8691268087d5fd6c6aef558447d7`.
- Native reference: original unmodified installed public v3.0.17 measured at BEFORE, NOT rerun for AFTER. `after/*.native.*` are exact copies of `before/*.native.*`, explicitly marked reused in `after/runs.json`.
- Both source clients and all fixtures are preserved. Native uses public processURI(uri,method,version) and m_rulesMessages; Rust uses tx.messages(). Neither uses intervention calls or instrumentation.
- BEFORE artifact `13e9cbbf-f57c-46ad-b1e8-5c8a6c03cb12`, SHA256 `ada28d7af338c19df5da07ea30491c77dc99a351729d1280d28a72de66b9b368`, was downloaded and verified; AFTER compiled the preserved source client afresh in disposable local clone `/tmp/t2268-pair/source`. Primary product checkout untouched.

### Physical continuity limitation

The turn environment reset removed `/tmp/t2268-pair` including original physical fixtures. Exact historical inode continuity is therefore NOT available. Restored fixture bytes and lengths were asserted identical to original per-consumer records in `before/runs.json`, without regenerating fixtures. `after/restoration.json` records both old and new identities and hashes. Each AFTER Rust consumer read the restored identical physical rule and URI paths with unchanged identity/hash checked before/after consumption. BEFORE Rust/native did read the same original physical paths; AFTER shares byte-identical restored inputs, not proven same historical physical files. This is a disclosed continuity constraint, not a claimed success. Original `REPORT.md` describes original BEFORE measurements only.

## Results (12 configurations, 177 transactions)

| Observable | BEFORE equal | AFTER equal |
|---|---:|---:|
| Exact ordered phase/rule/message/logdata stream | 18/177 | 66/177 |
| Numeric selected count | 93/177 | 177/177 |
| Limited projection excluding selected-name metadata | 81/177 | 81/177 |

All configs accepted both. Both sides' known-method, known-URI and later witnesses and phase-return checks passed. AFTER Rust phase returns Continue, original native phase returns 1. These are public return observations, NOT status or intervention evidence. `analyze.py after` passes 354 original-native expected count/hit assertions and load/return/witness checks; it does NOT assert cross-engine compatibility. Actual comparison booleans and normalized ordered records retained per transaction. No rows sorted, no transaction identities merged. Raw nondeterministic native prose retained; normalization only extracts OBS semantic fields as documented in BEFORE report.

### Unresolved slash selected-name behavior

Exact original public tx0 `/market?HaMpEr=APRICOT`, same public rule config:

- Native 225503: `1|ARGS_GET_NAMES:regex(^hamper$)`; 225505: `HaMpEr|ARGS_GET_NAMES:HaMpEr`; body 225506: `1|1|HaMpEr|ARGS_GET_NAMES:HaMpEr`.
- AFTER Rust 225503: `1|ARGS_GET_NAMES:regex(^hamper$)`; **no 225505**; body 225506: `1|0|empty|empty`.

Thus count metadata is now correct but actual selected-name matching/action effects are not. On repeated distinct names `/market?HAMPER=PLUM&hamper=PEACH&HaMpEr=APRICOT`, native slash lower later is `3|3|HaMpEr|ARGS_GET_NAMES:HaMpEr`; AFTER Rust `3|0|empty|empty`. Altered basket labels show the same defect. Case defaults and inline reset numeric counts now agree across this finite input set. Nonmatching controls remain zero. Do not infer the name action value from corrected count metadata.

Separate literal multiplicity control remains OPEN and outside this fix: original tx5 native later `2|2|HaMpEr|ARGS_GET_NAMES:HaMpEr`, Rust `2|1|HaMpEr|ARGS_GET_NAMES:HaMpEr`. Existing ARGS_GET value/count controls retain 15/15 numeric and limited equality, only 4/15 full equality because name metadata differs.

## Build, checks and reproduction

AFTER command `cargo build --locked -p modsec --example t2268_pair` separately passed on above exact source endpoint, stable toolchain and debug default configuration; `after-build.log` retained. Cargo.lock hash and explicitly allowlisted rustc/cargo versions in `after-environment.txt`, unchanged lock from BEFORE. No tests, Clippy, formatting, unsafe/Safety, official/CRS or acceptance execution claimed. Observation/assertion script run passed separately; its summary is in `after-analysis.log`.

For native+BEFORE reproduction see original `reproduce.sh` at exact base. For AFTER extract evidence to `/tmp/t2268-pair/evidence`, clone repository to sibling `/tmp/t2268-pair/source`, checkout exact AFTER endpoint, then `sh /tmp/t2268-pair/evidence/reproduce-after.sh`. This compiles preserved Rust source and runs only Rust, reusing recorded native output explicitly. Do not run prepare.py between stages. `run-after.py` asserts endpoint and original fixture byte identity and records consumer identities. New replay inodes are not historical continuity. Source-only bundle excludes binaries, target, Git and full environment.

Scope remains local finite ordinary synthetic fruit pass/log only. Public #1082 fenced examples and erratum hashes retained from original full public discussion reading. No traffic, credentials, corpus, security experiments, instrumentation, interventions or product changes. No general compatibility or Gap closure claim; original BEFORE report limitations still apply. A corrected production checkpoint needs a new concrete Rust-only AFTER request, not repetition of native measurements.
