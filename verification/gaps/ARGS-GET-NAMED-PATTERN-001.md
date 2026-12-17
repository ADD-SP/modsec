# ARGS_GET named-pattern candidate selection (FAST)

Status: bounded fix implemented; residual candidate-effect mismatches remain open.

Separate count-specific gap: `T2201-ARGS-QUERY-COUNT-PATTERN` tracks selected-member count semantics and its `MATCHED_VAR_NAME` metadata. This record does not close candidate-effect residuals here.

## Observation and scope

At public integrated endpoint `2edb37f371c10ea274e16a5e6d0ab30206309e9d`, ordinary positive `ARGS_GET:/^basket_/` chain selection produced zero Rust events and six native events over three transactions. The literal selector and corresponding no-match controls agreed. The issue was selector matching: compiled target-list name patterns were not applied to query-member candidates. The fix uses existing compiled name-matching interfaces for slash-delimited `ARGS_GET` and `ARGS_POST` selectors. It does not alter candidate traversal, TX candidate ordering, exact named selection, syntax handling, or unrelated selector families.

At implementation checkpoint `2b79416bf3c5491690c2a0bf39d76be7609df5fc`, participating-designer paired observations report the public basket chain and simple-rule effects matching native, including later `TX.query_seen` reads; literal, miss, missing-selector, and neighboring #1023/#1033 controls remain matched. Overall projected stream agreement was 17/28 before and 24/28 after. Three candidate-effect variants and pattern-count selection still differ and are not claimed fixed. The complete source-only paired artifacts, raw ordered results, normalized observations, commands, versions, and limitations are retained under `evidence/`. See `evidence/CURRENT-REPORT.md` and `evidence/REPORT.md`; this is author evidence, not independent verification.

## Reproduction and limits

Use `evidence/current-reproduction.sh` and `evidence/current-verify.py` as documented in `evidence/CURRENT-REPORT.md`. Evidence is restricted to finite synthetic fruit-label pass/log rules and local transactions. It does not establish general compatibility or cover arbitrary selectors, count semantics, candidate ordering, or all APIs. No FFI, unsafe code, dependency, production libmodsecurity, or security-testing change is involved.
