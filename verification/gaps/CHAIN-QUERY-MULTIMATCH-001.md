# CHAIN-QUERY-MULTIMATCH-001 — query-chain multiMatch effects

Status: **historical partial correction; ordinary per-member template/query-round correction pending review; broader held limits remain open**.

The ordinary positive named-query chain starter path is addressed by PR #1056. On finite synthetic fruit-label inputs, a multiMatch starter with `t:none,t:lowercase` preserves each successful transformed candidate's observable parent rule message, TX counter, capture and RHS state before evaluating the later gate. The late gate may pass or fail; subsequent child, body, logging and control observations remain recorded. No recursive replay is used.

Historical evidence below predates integrated interior/channel and terminal repairs; its broad current-interior wording is superseded only within the fresh scope described in the T-2672 follow-up. The historical interior-query-member behavior was **not fixed or claimed as passing by PR #1056**. Paired observations show native v3.0.17 emits the outer starter ID with blank text for the interior propagation; it does not emit the interior member ID. Preserve the interior witnesses and counterexamples below for a separate follow-up. This is a functional compatibility gap, not a security finding.

## Evidence

The exact public-source excerpt crosswalk for the original chained-neighbor report is maintained in [`evidence/public-7793501680-crosswalk.md`](evidence/public-7793501680-crosswalk.md). That report is separate from the later PR #1056 paired measurement below: its 13/18 paragraph describes a pre-existing chained multiMatch difference, not an AFTER result for this PR.

`evidence/paired-1f06/` retains the newly accessible, source-only paired AFTER bundle at production HEAD `1f06db46a9cc2e5a52d7368fd00d400a6e910c2d`, including the exact production source hash, measurement/assertion scripts, physical rules and inputs, raw ordered observations, normalized comparison, commands, build and version records, and historical reports. Its endpoint check records that `crates/modsec/src/evaluate.rs` has SHA-256 `ea4227a8826823b6b44ac84b778a443ac03b1ef559cce58595328caaf0b8b674`; this is an evidence-only follow-up and does not modify production files. Native raw observations were reused byte-identically from the previously recorded run (11/11), not rerun. The paired measurement is participating-Designer evidence, not independent review. Historical BEFORE remains task fork `713dbad0855feb7da2ac977645851fe366d9b4f7`; the public #7793501680 input rules were unavailable and the fixture is explicitly reconstructed.

At exact production HEAD `1f06db46a9cc2e5a52d7368fd00d400a6e910c2d`, the report measures starter configurations at 38/90 agreeing rows BEFORE and 90/90 AFTER; total 81/198 BEFORE and 133/198 AFTER, with no previously agreeing rows regressed. Interior remains OPEN at 65/108 differing rows; the native interior witness uses the starter ID with blank text, not the interior member ID. Counts are ordered-message observations in the stated synthetic matrix, not a broad compatibility claim.

## Reproduction and limits

The archived scripts and exact commands are in `evidence/paired-1f06/REPORT.md`, `measurement-command.log`, `measure-after.sh`, `assert-current.py`, and `reproduce.sh`. The report gives the AFTER command `bash measure-after.sh /workspace /tmp/fresh1f06` followed by `python3 assert-current.py`; it states that archived native raw rows were reused, not executed again. The archived AFTER used a fresh locked Rust public-client build (`RUSTFLAGS="-D warnings"`), not native recompilation, unit/integration tests, Clippy or formatting. Scripts compile source clients and use installed unmodified ModSecurity v3.0.17. All samples are local synthetic data. Do not infer the unavailable original public rules: fixture reconstruction is a material limitation.

## Current ordinary interior assessment (T-2672)

Fresh public-API comparison at `dd33f44312c7eb75878142b81898e922a3695c55` finds no difference in 80 bounded observations isolating starter/interior/terminal rounds, adjacent identity and changed-return transformations, TX/capture, retained messages and structured delivery. See [inputs, raw observations, reproduction and precise exclusions](CHAIN-QUERY-MULTIMATCH-001/current/REPORT.md). No production repair is justified in that measured scope. Independent confirmation remains pending. Explicit member metadata and other excluded effects remain open, not implicitly passed.


## Per-member template and query-round follow-up (T-2748)

Fresh author measurement from `4bff7b2dfb254bfbd2fd28c54f1949606c565c62`
separates agreeing message-only observations from member RULE.msg/logdata TX
differences, premature descendant metadata on early starter records, final
terminal-round message context and query-round delivery under nolog. The focused
correction preserves member-effective templates separately from starter-owned
records and keeps the existing interior round behavior. AFTER: 132 configurations
at both public channel modes (2,112 transactions) agree; three literal-empty
declarations are rejected by both. See [exact inputs, both public clients, raw
BEFORE/AFTER streams, commands, scope and safety inventory](CHAIN-QUERY-MULTIMATCH-001/member-context/REPORT.md).
Independent review/confirmation is pending. The broader Gap and all held scope
remain open; these finite ordinary observations do not supersede unexecuted
historical or excluded cases.
