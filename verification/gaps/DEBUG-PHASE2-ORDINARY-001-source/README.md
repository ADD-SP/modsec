# DEBUG-PHASE2-ORDINARY-001 — recovered source-only evidence

## §5.5 identity and status

T-1636 / PR #851 / discussion #6365958104. Participating-designer measurement, NOT independent verification or review. Rust fixed SHA **a09488ffe0153d7484e77bfb760b746310c759e0**. Reference: unchanged local v3.0.17, pkg-config 3.0.17 and runtime `ModSecurity v3.0.17 (Linux)`. This recovers missing directly reproducible evidence, not the lost old raw logs. Both freshly compiled public clients actually executed; results were NOT inferred from tests. No new semantic counterexample in this limited scope; author and independent review retain the gap closure decision.

`versions.txt`, `native-source-provenance.json`, `native-installed-provenance.txt`, and `project.Cargo.lock` record provenance. The six checked reference source/header files match the official archive byte-for-byte; archive SHA matches mission Appendix A. No engine edits or instrumentation. No primary repository changes, traffic, live interactions, disruption or security testing.

## Exact inputs

`rules.template` was retrieved from the Apache code block in checked-in `verification/gaps/DEBUG-PHASE2-ORDINARY-001.md` at the measured SHA; only diagnostic destination becomes `@DEBUG_PATH@`. Rule 731201: phase2 ARGS_GET:fruit @streq apple; then 731202: phase2 REQUEST_METHOD @streq POST; both pass,nolog, debug4, engine On.

Actual physical configs: `ordinary.conf`, `labels.conf`, `zero.conf` in this bundle. Each unchanged physical case.conf was passed to BOTH clients, sequentially, using a fresh 0600 diagnostic file per client in one 0700 scratch directory. `labels.template` changes only pass,nolog to pass,log plus benign distinct msg/logdata. `zero.template` changes only debug4 to debug0 in ordinary fixture.

Each client loads each ruleset once, then runs three fresh transactions: POST /x?fruit=apple, GET /x?fruit=pear, POST /x?fruit=apple. For each, request headers once, request body once. Native processURI(uri,method,"1.1") uses correct argument order. Rust borrows the same method/URI and supplies the same parsed synthetic query values through with_argument_sources(Some(&args),None). No request body submitted on either side. This covers repeated input on a FRESH transaction, not repeated phase calls on the SAME transaction.

## Actual results

`*.stdout`: exact client output. Native load returns 2 (rule count), URI/phase1/phase2 all return 1. Rust load succeeds, phase1/phase2 all return Ok(Continue). `*.diagnostics`: exact selected source-derived ordinary payloads, NOT broad logs. Ordinary native file had 31 lines, of which 21 are shared; Rust 12, all relevant. Example:

```
fruit-tx1 [4] Starting phase REQUEST_BODY. (SecRules 2)
fruit-tx1 [4] (Rule: 731201) Executing operator "StrEq" with param "apple" against ARGS_GET:fruit.
fruit-tx1 [4] Rule returned 1.
fruit-tx1 [4] (Rule: 731202) Executing operator "StrEq" with param "POST" against REQUEST_METHOD.
fruit-tx1 [4] Rule returned 1.
```

Tx2 has the same operators followed by returned 0; tx3 repeats tx1. Native association is explicit public tx ID fruit-tx1/2/3, preceding REQUEST_BODY phase and immediately preceding operator rule ID. Rust records directly contain transaction token, phase:2 and rule. Native prefix normalization removes timestamp/redundant engine/URI fields; [4] and message payload remain EXACT. IDs remain distinct, no transaction merging. No universal per-rule-format claim. Unfiltered private logs excluded from bundle.

Both ordinary clients: 0 retained messages each transaction; actually registered callbacks produce 0 HOST records. This is not used to infer label delivery. Separate labels run: tx1 retains 2 and delivers 2 callbacks, tx2 0/0, tx3 2/2, in rule order. Both sides agree on message/data pairs apple retained/fruit data, pear retained/method data. Native independently reads public tx.m_rulesMessages (m_rule.m_ruleId, m_message, m_data) and registers RuleMessageLogProperty callback. Rust independently reads messages() and implements Observer::on_log_delivery. Callback lines printed during callback; retained items separately printed after phase2. Actual callback delivery was observed, not inferred from an old test's name. Rust phase2 messages are retained/delivered but no message_retained:phase:2 debug marker was observed or required here.

Zero run: same accepted rules and successful phase calls; both debug files exactly 0 lines. `normalized.json` is derived from actual outputs; `normalize.py` asserts equality of selected sequences, callback/retained counts and phase2 call counts for all cases. Empty diagnostic_evaluations at zero means no diagnostic records, NOT absence of evaluation.

## Reproduce

Extract bundle into private temp directory and use mission image with exact checkout, unchanged /usr/local reference, /opt official source/archive and recorded dependencies:

```
chmod +x run.sh
./run.sh /path/to/exact/checkout
```

run.sh rejects wrong SHA, compiles native.cpp with g++ -std=c++17 and pkg-config flags; cargo build -p modsec --locked uses fresh target; rustc --edition=2024 compiles NEW rust.rs public client against that library and actual dependency output directories. execute.py passes the SAME case.conf path to both, recreating private debug file for each; normalize.py extracts/compares. No new dependencies or lock modifications. Actual inputs: /tmp/fruit-phase2.Ums5cNzE/{ordinary,labels,zero}.conf. Executable native and rust remain there, excluded from SOURCE-ONLY archive. Archive retains executable script and C++/Rust source, exact fixtures, raw selected observations and normalization.

## Separate checks and bounds

C++ build PASS; locked Rust library build PASS; initial Rust-client compile failed E0463 due to Cargo output-directory layout, search-path adapter fixed BEFORE any execution; corrected Rust-client compile PASS. Six executions PASS; three normalized comparisons PASS. `commands-actual.txt` records failure/recovery precisely; final run.sh incorporates fix. No behavioral reruns performed. Tests/Clippy/formatting not run in this measurement-only task. Existing permanent regression is crates/modsec/tests/debug_log_level.rs::level_four_records_phase_two_ordinary_evaluation_only; author must retain it. This bundle supplements, not replaces, regression evidence.

Not measured: same-transaction phase idempotency, invalid destination/error paths, observer panic, phase1 matching-rule regression, other levels, audit, #843 response replay or broad formatting. Existing error/observer/sink constraints are NOT independently verified here. No new dependency version is introduced; bundled lock is existing provenance, not new admission assessment. Offline published advisory-reference metadata was checked in the official archive-identical CHANGES; see advisory-source-check.txt. This limited release-source check is not a comprehensive current advisory assessment; no security tests. Native source license Apache-2.0 (local LICENSE hash recorded), Rust package Apache-2.0. Reference is verification-only, never production linked. Applicable dependency/source/advisory checks remain with author/review. Results establish only this synthetic ordinary scope, not full compatibility or gap closure.
