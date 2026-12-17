# T-2268 final production AFTER measurement

Author-side participating Designer agent-5360 evidence, NOT independent review or approval.

## Exact endpoint and reproducibility

Actually built and executed 1ceccb28e0c262512c783621a3edf2a191a4add1 in clean disposable local source checkout. Actual task workspace.base verified using get_task: 08a954ffffbca112b11b8f9a093376cbdf48d0c5. Primary product untouched; only disposable example client added. Earlier reports and raw data retained, with their own endpoint provenance; supersedes prior AFTER conclusions only at this measured endpoint.

Original archive 975ae9e3-ebe3-4f45-9e97-6ce3ec57edad (SHA256 692b378c201c7483fa70e0601da059f17c343ec05ceaf88b5370916bc0d21787) restored into /tmp/t2268-pair/evidence. Earlier physical files again unavailable after turn reset: historical inode continuity NOT claimed. No fixture regeneration. Every rule/input length and SHA256 checked against original BEFORE measurement; before/after device/inode/length/hash unchanged around each new Rust consumer. Original native stdout/stderr reused byte-for-byte, NOT rerun. after-final/runs.json and restoration.json distinguish actual current Rust execution from reused native execution. Both consumers' historical/current identities preserved, not conflated.

Reproduce: extract archive into a directory with evidence/ and create sibling source/ as clean checkout of exact endpoint. Run `sh evidence/reproduce-after-final.sh`. This compiles client.rs using locked dependencies and runs only Rust against the restored shared physical fixture files. Original native public interface source, baseline records and reproduction retained in REPORT.md and reproduce.sh. Do not run prepare.py between measurement stages. No instrumentation.

## Results: behavior, not just assertions

12 configurations, 177 transactions. Load/return/method/URI/final witness assertions passed on recorded observations. Native expected count/hit assertions354/354 passed. Comparison command success does NOT mean compatibility. Numeric counts177/177 equal, exact ordered streams141/177 equal, limited projection156/177 equal. Limited projection intentionally excludes selected-name metadata and is not full equality. These totals happen to match previous measured endpoint while nine Rust transaction records changed; after-final/changes-from-replay.json identifies them.

Original public singleton tx0 is exact: rule225503 count `1|ARGS_GET_NAMES:regex(^hamper$)`, rule225505 fruit `HaMpEr|ARGS_GET_NAMES:HaMpEr`, rule225506 later `1|1|HaMpEr|ARGS_GET_NAMES:HaMpEr` on both. Repeated identical public tx5 remains exact, later `2|2|HaMpEr|ARGS_GET_NAMES:HaMpEr`.

Repeated distinct lower/mixed tx12 URI `/market?HAMPER=PLUM&hamper=PEACH&HaMpEr=APRICOT`:
- count both3;
- later TX now agrees: both `3|3|HaMpEr|ARGS_GET_NAMES:HaMpEr`;
- but public rule225505 fruit log still differs: native `HaMpEr|ARGS_GET_NAMES:HaMpEr`, Rust `HAMPER|ARGS_GET_NAMES:HAMPER`.

Lower/mixed tx8 `/market?hamper=APRICOT&HAMPER=APRICOT`: later TX now agrees at `2|2|HAMPER|ARGS_GET_NAMES:HAMPER`; native fruit HAMPER vs Rust hamper still differs. Altered basket labels reproduce it: tx12 native fruit BaSkEt vs Rust BASKET, later both BaSkEt. This is an in-scope public message observation mismatch, not merely internal execution order. No claim the entire reported scope is compatible.

All inline-reset variants15/15 exact. Public11/12, lower/mixed13/15 each exact. Outside-scope literal controls7/15 each remain OPEN; broader value metadata4/15 exact (limited15/15) remains outside scope. All raw ordered output, normalized records, per-transaction assertions and summaries under after-final/.

## Separate command outcomes and limits

- Build: `cargo build --locked -p modsec --example t2268_pair`, exact endpoint, default stable debug configuration: PASS, after-final-build.log.
- Execution: `python3 run-after-final.py`: PASS (12 Rust consumers; original native reused).
- Analysis: `python3 analyze.py after-final`: PASS for assertions above; differences reported, not asserted away.
- Packaging-only helper initially had unmatched parenthesis; corrected and rerun successfully; no impact on completed build/execution/analysis.
- Engine tests, Clippy, formatting, Safety: NOT run or claimed. Product author owns checks.

Allowlisted compiler/source/lock versions in after-final-environment.txt; original native version/options retained in environment.txt. No full environment, credentials, binaries or Git databases archived. Finite ordinary synthetic fruit pass/log observations only. No traffic, intervention calls, instrumentation, corpus, security testing, acceptance or independent evidence. Existing reports' limitations remain applicable. Source-only evidence screened by file list and known measurement contents. Physical files remain at /tmp/t2268-pair this turn; archive provides byte restoration if reset.
