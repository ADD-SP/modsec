# Native ordered standalone default: actual measurement

T-1691 participating-design evidence, 2026-12-16, OrderedDefaultSemantics. Native measurement only: not Rust independent verification or approval. No repository files or upstream sources edited. No executable/build tree in archive.

## Reproduce in scratch

Extract anywhere local; enter `ordered-default-native`; run `./environment.sh`, `./run.sh`, `python3 summarize.py`. Requires supplied local `/opt/modsecurity-3.0.17`, `/usr/local` installation, C++17, pkg-config, Python 3. The runner compiles the client to a temporary `/tmp` executable and removes it afterward. Exact inputs/orders are in `run.sh`; actual commands/statuses in `raw/*.command`, `raw/*.status`. Primary equivalent invocation:

```sh
c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/native-ordered-default
/tmp/native-ordered-default PEAR '/fruit?fruit=PEAR' \
 fixtures/on.conf fixtures/before.conf fixtures/default.conf fixtures/after.conf
```

Each source argument is read from its own physical file and passed to a separate public `RulesSet::load(text, path)` on the same ruleset. Only `inline-middle`/`concatenated-first` use combined-file controls; those bytes equal the ordered separate fixture bytes. Public retained rules/origins and engine mode are read after each successful load. Transactions call processConnection, processURI(uri, method, "1.1"), addRequestHeader and processRequestHeaders, then read public tx.m_rulesMessages via rule_message.h: ID, origin, phase, message, data, reference, match. No instrumentation, configured callback or sink. Native normal fallback stderr is preserved.

## Actual observations

`observations.tsv`: 25 cases. `raw/`: full unnormalized stdout/stderr/status. Each of 23 accepted cases reuses one ruleset across three fresh transactions: chosen input, PLUM miss, chosen input again (69 transactions). Connection/URI/headers returns were all 1. Every PLUM has zero messages; every final fresh transaction repeats the first marker sequence. Failed loads exit before transactions.

- Default-only file accepts with return 0, no added rule. Sequential On/before/default/after returns 0,4,0,4. PEAR matches lowercase markers **1100,1102,1200,1202**, not uppercase controls. Original per-file origins retained. Default first/middle/last gives the same markers: final default affects earlier AND later independently loaded rules, not merely future-source inheritance.
- No-default control returns 0,4,4, matches uppercase **1101,1103,1201,1203**. Inline/concatenated controls match lowercase IDs but retain one combined origin; alone they do not establish separate-load semantics.
- Inherited lowercase + explicit trim, padded ` PEAR ` and `/fruit?fruit=%20PEAR%20`: IDs **1300,1302**, data pear, public reference `t:lowercase,t:trim`. Same when trim source is loaded BEFORE default. Explicit trim without default matches uppercase **1301,1303**, data PEAR. Lowercase without trim matches neither padded control.
- Inherited trim + explicit lowercase: **1400,1402**, reference `t:trim,t:lowercase`. Explicit trim/lowercase with default lowercase: **1500,1502**, reference `t:lowercase,t:trim,t:lowercase`. Explicit lowercase/trim: **1600,1602**, reference `t:lowercase,t:lowercase,t:trim`. Default lowercase/trim and trim/lowercase both match **1100,1102**, retaining their respective reference order. These public references report order; trim/lowercase commute on these inputs, so equal matches alone do not distinguish order.
- Explicit t:none cancels inherited lowercase: uppercase **1701,1703**, data PEAR, no transform reference. Native control only; no requirement to enlarge bounded Rust contract.
- Missing/empty fruit argument yields only METHOD **1100,1200**. Mixed-case PeAr yields same lowercase markers as PEAR.
- First explicit mode wins across separate files: On then Off remains 1/On, matches **1200,1202**; Off then On remains 0/Off, no matches. No DetectionOnly directive or detection-mode transaction. Mode=3 on rejected combined load is the unset property before successful merge.
- **Bounded limitation:** duplicate phase-1 defaults in ONE file reject -1 with source-labelled error; same file loaded twice independently accepts 0,0, with reference `t:lowercase,t:lowercase`. Rust candidate-wide duplicate rejection must be documented as a typed limitation, not claimed as native across-call rejection. Unknown t:fruitUnknown rejects -1 with source-labelled parser error. Native strings are not Rust typed errors.

## Environment and limitations

`environment.txt` records exact official archive SHA-256 f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50; installed library hash; runtime/pkg-config 3.0.17; compiler, configure flags and component summary. Sample relevant sources and installed headers compare byte-identical to release archive. Historical configure label v3.0.16-70-g19257539 and runtime v3.0.17 are both preserved. No upstream rebuild or whole-build provenance attestation.

Offline license/source/advisory metadata review used pinned archive, Apache-2.0 LICENSE, SECURITY.md, official CHANGES fixed advisory identifiers. No network freshness check or vulnerability reproduction; not a comprehensive current audit. No Rust dependencies changed; optional cargo audit/deny not run. Only allowlisted nonsensitive paths/versions/build settings collected, not full environment/cache/credentials.

Only local offline synthetic fruit inputs. Padded methods are direct public-API synthetic inputs, not real HTTP method-validity claims. No network/live interaction, detection configuration, intervention configuration/readback, body phases, processLogging/audit phase, attacks, vulnerability testing or instrumentation. Messages read after request headers. Raw fallback unique IDs remain unchanged; TSV extracts ordered marker IDs only, not normalized transactions. Does not establish arbitrary mutable policy, includes/chains/other phases, general defaults, immutable Rust publication, typed Rust errors or Rust before/after results. Author owns those runs, separate locked targets, permanent regressions, bilingual feature docs and §5.5. No project-authored unsafe/FFI wrapper changed here; author must assess indirect §6.4 scope separately.
