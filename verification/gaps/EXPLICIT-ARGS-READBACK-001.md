# Explicit aggregate argument readback (host API)

- Category/status: confirmed host readback regression; fixed in PR #1071, pending independent verification.
- Scope: Rust `Transaction::readback` aggregate `ARGS` and `ARGS_NAMES`; no rule-evaluator or native API claim.
- Original failing revision: `0a6cb5517425346df1b2f946e6e053e08f8ca52f` (integrated public #1061, #7798210192).
- Fixed revision: `29d4e935862571b07399caa1aeed498706792aad`.
- Cause: aggregate composition appended the explicit query source and then the legacy/combined argument projection, which already contained that query source, duplicating the union when an explicit form source was present, including an empty one. The fix composes selected source projections without re-appending already represented explicit query entries.

## Synthetic Rust reproduction and controls

Input through safe public API: `POST /x?ignored=uri`, header `Content-Type: application/x-www-form-urlencoded`, explicit query byte arguments `fruit=pear`, `berry=lime`, explicit form `Some(&[])`. There is no submitted form body. Expected aggregate values are exactly ordered `(fruit, pear), (berry, lime)` and names `[fruit, berry]`; keyed reads retain their ordinary source selection. At original revision, aggregate `ARGS` and `ARGS_NAMES` repeated the combined entries (the original observable counterexample); at fixed revision they occur once. The permanent exact-byte regression is `aggregate_readback_composes_explicit_query_and_empty_form_once` in `crates/modsec/tests/readback/transaction.rs`; it also repeats the read and verifies stable output.

Related permanent readback tests retain coverage for explicit query selection (`readback_keeps_explicit_query_source_precedence_after_phase_one`), explicit form authority (`aggregate_args_readback_includes_authoritative_host_form_even_when_empty`), repeated values, query-only/form-only and parsed-query/body paths. Source selection and phase behavior were not changed. Explicit sources for other host inputs were reviewed: request headers/cookies and response data have distinct projections and were not routed through this aggregate argument composition; no applicable duplicate path was found. No native API was invented or exercised.

Provenance/results: original revision is the actual integrated parent supplied for the regression, not the moving main head. The before observation is the original Rust safe-API counterexample; after observation is the public Rust regression at fixed revision. `cargo test -p modsec --test readback` passed (28 tests) on the pre-merge implementation; after integrating main this focused suite must be rerun. This record is a synthetic local Rust observation, not native equivalence evidence. No live traffic, credentials, instrumentation, or real multipart input used.
