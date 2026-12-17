# ARGS_GET selected-member count mismatch (T-2201)

- **Category:** Compatibility behavior
- **Status:** Count value regression fixed in PR #1068; observable regex metadata residual remains open.
- **Discovered:** Public PR #1040 comment #7797524719; task base `7f4af0d951bcc483472c7a8b067d15ef70ee73d9`.
- **Scope:** Count of ordinary `ARGS_GET` members selected by supported slash-delimited positive name patterns. This record is distinct from `ARGS-GET-NAMED-PATTERN-001` candidate selection and `ARGS-QUERY-NAME-PATTERN-001` query-pattern effects. It does not close their residuals.
- **Fix:** PR #1068 at initial head `07ae8c054718b0d07f0fbc627a0708c2c785f4d0` delegates selected-member counting to the existing selector semantics. Literal and whole-collection paths remain guarded. Rust regression is in grouped `request_count` test target.

## Counterexample and controls

The original public count rule uses `&ARGS_GET:/^hamper_ @eq 2` (exact syntax/input preserved in `fixtures/count.conf` and `fixtures/original.tsv`; public text in `public-comment.md`). The Designer's source-built BEFORE run observed native count-triggered log event 219330 while Rust did not; both emitted literal control 219331. Across the distinguishing set, repeated matching keys, distinct matching keys, missing/single/empty values, unrelated names, literal and whole-collection controls, renamed ordinary pattern, and preparation are retained in the fixtures and raw ordered observations. At BEFORE, matching pattern counts failed in Rust (including repeated=0 versus native=2); literal and whole controls agreed. `REPORT.md`, `before/`, manifests and build/version receipts document exact scope and commands.

The participating Designer's paired AFTER is at `07ae8c054718b0d07f0fbc627a0708c2c785f4d0`: original public count became native=Rust with seven ordered OBS rows; literal and whole controls agree; numeric pattern counts and downstream numeric TX readback agree for both original and renamed pattern. Full OBS equality is not achieved: native `MATCHED_VAR_NAME` is `ARGS_GET:regex(^hamper_)`, Rust `ARGS_GET:/^hamper_/`; the difference propagates to phase-2 `TX.saved`. Full ordered stream equality is 3/5, not 5/5. Complete source/raw package is retained here: archive ID `c12fc692-9f22-4988-a31a-abe74311e55a`, SHA-256 `db477cf7e7cc96f3518b34654315ca8c46d606dff518c903434ef8978fa5f64a`; `AFTER-REPORT.md`, `after/`, and `MANIFEST-combined.sha256` contain the report, sources, inputs and raw observations. Package was restored byte-for-byte; no physical inode continuity across turns is claimed.

## Evidence and reproduction

BEFORE source archive SHA-256: `8f2b3801ce9b436f215b9837906a0911c9ed04ce56b34528495ea9bedeb45c79`, retained as source, fixtures, raw outputs and reports in this directory. Its own report says its measurement was made at task base and is not independent verification. `reproduce.sh` documents source-built clients and same input/config paths. Installed public engine is unmodified v3.0.17 as recorded in `versions.txt` / `native-features.txt`; this is an isolated finite synthetic fruit-label comparison only. After evidence availability and durable retention, request incremental review. Do not request merge while the inherited T-2199 target-update regression or this metadata residual remains unresolved.

## Relationship and limitations

Cross-linked from `ARGS-GET-NAMED-PATTERN-001.md` and `ARGS-QUERY-NAME-PATTERN-001.md`; pattern-count selection is an independent count-specific gap. No candidate effects, target mutations, combined names, chain updates, arbitrary regex behavior, unsupported-form semantics beyond typed regression checks, or general compatibility are asserted. T-2199 `message_named_args_target_retains_added_candidate_metadata` remains a separate inherited failure and was not changed by this increment.
