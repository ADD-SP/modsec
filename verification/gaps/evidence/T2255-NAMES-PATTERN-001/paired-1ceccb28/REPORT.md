# T-2268 author-side paired BEFORE evidence

Measured by participating Designer agent-5360, NOT independent verification.
Actual task workspace.base and disposable checkout HEAD: `08a954ffffbca112b11b8f9a093376cbdf48d0c5`.
Primary product unchanged. Source-only local clone at `/tmp/t2268-pair/source`.

## Public provenance and physical pairing
Read full #1082 discussion via read_discussion, all 8 items, next_offset null.
Public report #7800732748 and erratum #7800747051 retained verbatim. Extracted all four fenced blocks verbatim; `public-extraction.json` proves bytes/hashes equal extracted fences. Original public config SHA256 `099e2c341916ddfa10465c48cfcc1bd8bce3ba6cd8038fc0ea31a6ec06a6e1c5`; original input SHA256 `e23b9fee3453f61e0e3b13e832192ac5c18712fe6a8d58b4459c046085d3f1c8`. This reproduces public specified bytes, not historical inode/absent private source bytes. All three selectors changed for literal control per erratum.

Each side reads the SAME full physical config and input paths, with unchanged device/inode/SHA256 checked after each consumer (`before/runs.json`). Fixtures are retained in `/tmp/t2268-pair/evidence`; do not regenerate for AFTER. Original public source clients compiled afresh; no archived tools executed, no instrumentation or engine edits. `prepare.py` documents finite derivative inputs: original 12 ordered transactions plus three repeated-distinct-name controls, four simple patterns and literal, altered basket/fruit labels and IDs 226800–226806, and existing ARGS_GET value/count control. 12 configurations / 177 paired transactions. Each config loaded once per consumer and reused for fresh transactions.

Connections 127.0.0.1:15555 to 127.0.0.1:8080; GET, Host fruit.invalid, HTTP/1.1; no body/response. Native processURI(uri,method,version), public m_rulesMessages and original log(); Rust tx.messages(). Process connection, request headers, request body; no intervention calls, no network traffic. All installed native phase returns 1; all Rust returns Continue. Phase returns do not establish matching/status.

## Actual BEFORE findings
All configs accepted both. Exact ordered (phase, rule ID, message, logdata) equality **18/177**; numeric counts equal **93/177**. Limited projection excluding count/selected-name metadata and later name field equals **81/177**, NOT full compatibility. Raw stdout/stderr plus normalized.json and per-transaction assertions retained. No sorting, selected-name rewriting or merging transaction identity. Raw native timestamps/random IDs remain in raw logs; normalized OBS retains transaction index and order, omits nondeterministic prose only.

Exact original public tx0 `/market?HaMpEr=APRICOT`:
- Native 225503 `1|ARGS_GET_NAMES:regex(^hamper$)`; 225505 `HaMpEr|ARGS_GET_NAMES:HaMpEr`; 225506 `1|1|HaMpEr|ARGS_GET_NAMES:HaMpEr`.
- Rust 225503 `0|ARGS_GET_NAMES:/^hamper$/`; no 225505; 225506 `0|0|empty|empty`.
Native default lower/mixed accepts all hamper physical case spellings, reset-lower only `hamper`, reset-mixed only `HaMpEr`. Rust slash name selection always zero before, including lowercase. Nonmatching `other` remains zero. Altered basket labels reproduce missing selection, excluding original identifier hardcoding as an explanation.

Order/multiplicity witness: `/market?HAMPER=PLUM&hamper=PEACH&HaMpEr=APRICOT` native slash lower later `3|3|HaMpEr|ARGS_GET_NAMES:HaMpEr`; public native stream emits ONE fruit message, despite three action effects. Native literal control later `3|3|HAMPER|ARGS_GET_NAMES:HAMPER`, Rust literal `3|1|HAMPER|ARGS_GET_NAMES:HaMpEr`. Separate literal defect remains OPEN and outside this fix. Duplicate identical original tx5 native literal `2|2|HaMpEr|ARGS_GET_NAMES:HaMpEr`, Rust `2|1|HaMpEr|ARGS_GET_NAMES:HaMpEr`.
ARGS_GET value/count controls: numeric counts and limited value/hit/saved projection equal 15/15; full equality only 4/15 because selected name metadata differs. Do not conflate numeric count selector metadata with selected physical name action values.

## Assertion outcomes versus observations
`analyze.py before` passed 354 explicit native expected numeric count/hit assertions, known method/URI/final witness checks for both sides, successful load and phase-return checks. Per-transaction comparison booleans are observations, NOT assertions of full equality. No engine tests, Clippy, formatting, workspace, official/CRS suites, unsafe/Safety, random or acceptance run claimed. C++17 source build and `cargo build --locked -p modsec --example t2268_pair` separately passed. Initial analysis wrongly assumed empty native stderr; corrected to validate retained standard 'Server log callback is not set' lines. No measurement rerun needed; these are original logs.

## Reproduction and limitations
Use source checkout at exact above SHA, copy source clients, build via `sh reproduce.sh /absolute/disposable/source EXACT_SHA before-replay`; files resolve from script directory. `prepare.py` verifies public extraction and generates fixtures ONCE, not between measurements. Original actual commands are reproduced by script; initial build logs `native-build.log`, `before-build.log` and bounded environment/version record retained. Public runtime and pkg-config v3.0.17; original tar and installed library hashes in environment.txt. Only explicitly nonsensitive version/build/path values collected; no full environment/cache/credentials archived. No binary, Cargo target or Git database in bundle.

This is local ordinary synthetic pass/log measurement only. No claims for audit/error sink equivalence (native default missing-callback stderr retained), every RuleMessage field, intervention/status, POST/JSON/form/body/response/logging phase semantics, persistent state, chains/multiMatch, transformations, broad selector families, historical endpoint replay, general compatibility, independent evidence or Gap closure. Comparison of original log() fields limited to OBS semantic fields; full Rust Debug and native raw messages remain available. API return values recorded, not treated as status evidence. Physical continuity across later turns must be checked against runs.json; if workspace reconstruction occurs, disclose restoration rather than claim inode continuity.
