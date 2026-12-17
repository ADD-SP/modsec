# T-2268 corrected AFTER / combined evidence index

Participating Designer agent-5360 measured author-side evidence; NOT independent review, approval or Gap closure. This supersedes the first AFTER findings only for the new endpoint. Original BEFORE and first AFTER reports/observations remain unmodified.

## Provenance and reproduction

- Actual task workspace.base and measured BEFORE: `08a954ffffbca112b11b8f9a093376cbdf48d0c5`.
- First AFTER: `35b17d72ff6d8691268087d5fd6c6aef558447d7` (see COMBINED-REPORT.md).
- Corrected AFTER, requested by author and actually checked out and measured: `5b726774bc759fba91deac1a90fc9d2b30dd6df0`.
- Original installed unmodified v3.0.17 native observations reused without rerunning; corrected native stdout/stderr copies are byte-identical to BEFORE and marked REUSED in runs.json. Native sources use pkg-config modsecurity and public processURI(uri,method,version), m_rulesMessages. Rust source uses tx.messages(). No intervention calls or instrumentation.
- Verified source archive `948dace6-8ce8-489f-8b77-ff6f70613116`, SHA256 `5788a7787f2720d4b1bdc3fa330eb25e6c1150a856ad122662755194c6404021`, restored evidence from prior turn. Original /tmp physical files had again vanished in turn reset. Byte and length identity versus original BEFORE fixture records asserted for every consumer. Historical inode continuity is unavailable, not claimed. All original BEFORE native/Rust consumers used the same original physical files; new Rust consumers used byte-identical restored physical paths whose identity/hash were checked before and after each run. See after-corrected/restoration.json. No fixture regenerated.
- Disposable local source clone `/tmp/t2268-pair/source` from authorized /workspace, detached at exact requested endpoint. Only added client example there; primary product untouched and clean. Build from preserved source, no archived binary used.

Reproduce: extract evidence to `/tmp/t2268-pair/evidence`, clone repository to sibling `/tmp/t2268-pair/source`, checkout exact corrected endpoint, run `sh /tmp/t2268-pair/evidence/reproduce-after-corrected.sh`. This compiles Rust source and executes Rust only, reusing original native measurements explicitly. For native and BEFORE replay use original reproduce.sh/REPORT.md at actual base. Never run prepare.py between stages. Historical filenames/inodes cannot be recreated by replay. Both old and corrected scripts retained; no source binaries/target/Git included.

## Results: 12 configurations, 177 transactions

| Observable | BEFORE | First AFTER | Corrected AFTER |
|---|---:|---:|---:|
| Exact ordered phase/rule/message/logdata stream equal |18/177|66/177|114/177|
| Numeric selected count equal |93/177|177/177|177/177|
| Limited projection excluding selected-name metadata equal |81/177|81/177|129/177|

All configurations accepted; public returns preserved (native 1, Rust Continue). Known method/URI/final witnesses passed both sides. Analysis separately passed 354 original-native expected count/hit assertions plus load/return/witness checks; cross-engine equality booleans are actual observations, NOT asserted success. No sorting or merging transaction IDs. Original normalization retains ordered OBS semantic fields and per-transaction identity, omitting nondeterministic native prose only. Raw stdout/stderr retained. See corrected normalized.json, assertions.json, summary.json and run log.

Original public singleton tx0 `/market?HaMpEr=APRICOT` now exact: both 225503 `1|ARGS_GET_NAMES:regex(^hamper$)`, 225505 `HaMpEr|ARGS_GET_NAMES:HaMpEr`, later 225506 `1|1|HaMpEr|ARGS_GET_NAMES:HaMpEr`. Simple case defaults and inline reset numeric counts agree. Nonmatching controls remain zero. Altered basket-label controls reflect the same singleton improvement, not a claim based solely on original labels.

### Still unresolved: slash selected-name multiplicity/order

Lower tx12 `/market?HAMPER=PLUM&hamper=PEACH&HaMpEr=APRICOT`:

- Native fruit `HaMpEr|ARGS_GET_NAMES:HaMpEr`; later `3|3|HaMpEr|ARGS_GET_NAMES:HaMpEr`.
- Corrected Rust fruit `HAMPER|ARGS_GET_NAMES:HAMPER`; later `3|1|HAMPER|ARGS_GET_NAMES:HAMPER`.

This is distinct physical case spellings, not just duplicate literal control. Original public tx5 `/market?HaMpEr=APRICOT&HaMpEr=APRICOT` also remains native later `2|2|HaMpEr|ARGS_GET_NAMES:HaMpEr` versus Rust `2|1|HaMpEr|ARGS_GET_NAMES:HaMpEr`. Native emits one fruit message but multiple observable action effects; equal log message count does not establish multiplicity equality. These findings reported to author with exact endpoint.

Separate literal control remains OPEN/outside fix, including prior metadata and duplicate effects. Existing ARGS_GET value controls retain 15/15 numeric and limited projection equality, 4/15 full equality; metadata difference unchanged. Not a general compatibility success.

## Separate command outcomes and limitations

- Build: `cargo build --locked -p modsec --example t2268_pair`, corrected exact endpoint, stable default debug profile: PASS, actual source compiled (21.28s), log retained.
- Comparison/assertion script: `python3 run-after-corrected.py` then `python3 analyze.py after-corrected`: PASS as specified above; does NOT assert overall compatibility.
- Engine tests / Clippy / formatting / Safety: NOT run or claimed by this Designer. Author owns product checks.

Versions and unchanged Cargo.lock hash scoped to allowlisted compiler/build values in after-corrected-environment.txt. Native versions/source integrity/options remain original environment.txt. No full environment, caches or credential settings collected. All clients, original public excerpt/hash extraction, fixtures, raw/normalized data, endpoint records, commands and reports retained in this source-only bundle. Original REPORT.md limitations apply: finite benign ordinary fruit pass/log transactions only, no security experiments, traffic, intervention/status, instrumentation, corpus, official/CRS suites, acceptance, general compatibility or independence claim. Physical continuity limitation is explicit rather than silently replaced with content equality.
