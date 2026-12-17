# REQUEST-HEADER-NAME-PATTERN-001: ordinary request header name patterns

- Category: missing ordinary request-header name-pattern support / behavioral differences.
- Status: implementation present; independently unresolved, keep open.
- Scope: one positive slash-delimited selector in ordinary `REQUEST_HEADERS` or
  `REQUEST_HEADERS_NAMES`; matching name/value association, visible messages and TX
  effects, literals/bare collections, no-match and fresh transactions. Excludes
  response metadata and mixed selectors.
- Discovery/public example: PR #1098 discussion comment #7802548330, exact examples
  780205, 780207, 780244, 780246. Public comment body and exact input bytes are
  preserved under `evidence/public-comment.md`, `public-rules.conf`, and
  `public-inputs.tsv`.
- Author paired evidence: `evidence/FINAL.md` and the full sibling artifacts. Exact
  BEFORE base `1e40bc75ac8961c8f5174e39a0794acd00ea228a`; final measured AFTER
  `403d0fd63f1b174999f2ea674e4fc4a8bb213d4e`; archive artifact
  `e6e48e0c-f439-4689-9a38-63968e139f71`, SHA-256
  `ed18e889f0b88cfbdbcf26af77ce9573d0650923f70b45371f045e19508d56e5`.
- Actual observed result: all supplied configurations loaded. AFTER ordered retained
  message equality was 15/27 (BEFORE 6/27), selected-message equality 15/27, controls
  27/27; twelve differences remain. This is author-only evidence, not independent
  confirmation, and the measured AFTER predates the latest test-only checkpoint.
- Permanent regression: `crates/modsec/tests/header_name_selectors.rs`,
  `ordinary_request_header_name_patterns_retain_associated_values_and_effects`.
- Independent re-verification and dedicated current-head §6.4 per-object assessment
  required. Keep open until both are recorded; no compatibility closure claimed.
- Limits: finite synthetic fruit-label pass/log examples only. No malformed selector
  measurement, mixed-selector or response-metadata claim, instrumentation, traffic,
  intervention, private API or security testing.

## Related negative-selector regression (T-2381)

The positive ordinary request-header name-pattern fallback must not leak into
negative-selector compilation. PR #1107 (public comment #7806506347) introduced
the ordinary positive request-header fallback; PR #1096 (public comment
#7806507115) and review comments #6391514348 and #6391498508 identify that the
existing `target_exclusions::compiled_selectors_apply_exclusions_to_borrowed_candidates`
assertion passed on parent `5999439bb1d38ace61d25742069b60f206eac375` but failed
after integration at `4b6b4aca75ef15dcb07c9f17d38714fdceebdb67`. The fix scopes
malformed slash-selector literal fallback to positive request-header selectors;
negative malformed selectors continue to be rejected. This is a Rust regression
repair, not independent or native confirmation of the positive behavior. The
targeted component assertion plus `target_update`, `request_fields` name-selector,
and §2.1 checks are recorded in the repair PR. No unrelated evaluator ordering,
pattern-count, ByMsg, query, response-metadata, or native behavior is claimed.

## T-2564 ordinary pattern-order follow-through (open)

Public #1154 comment 7820706153 is reproduced on assigned integrated
edc150fff08b023144f65b0ad53e58c794a5eb8b with new public clients and X-Herb /
X-Leaf / x-herb. Pattern value effect order and final name differ: native ends
X-Leaf=mint, Rust x-herb=sage. Adjacent bare/pattern capture is independently
tracked as SELECTOR-A2-HEADER-CAPTURE-001, not merged as the same cause.
At 2aa48cbe6ad04f56cee5022174ce161a39097575 ordinary pattern header effects and
scalar selection use the existing safe dictionary projection; request and
response NAMES controls are included. Evidence and active permanent tests:
verification/header-garden/README.md. All 12 author paired streams agree;
this does not close the original unmeasured/residual scope or independently
clear §6.4. Keep OPEN pending independent current-head and integrated checks.
