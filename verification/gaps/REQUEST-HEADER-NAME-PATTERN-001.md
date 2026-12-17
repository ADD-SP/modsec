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
