# Ordinary request-header name patterns

The target-list compiler accepts a slash-delimited name pattern for a single
positive ordinary `REQUEST_HEADERS` or `REQUEST_HEADERS_NAMES` selector. It
matches header names case-insensitively, while a `REQUEST_HEADERS` match keeps
the original name associated with its value. Literal selectors, bare
collections, and the historical literal/no-match behavior for malformed
request-header slash selectors remain unchanged. This scope does not claim
mixed-selector or response-metadata compatibility.

## Verification record

The author-side v3.0.17 paired observations, public input provenance, physical
shared rules and inputs, source clients, raw ordered outputs, normalized records,
version/configuration records, and reproduction scripts are in
`verification/gaps/REQUEST-HEADER-NAME-PATTERN-001/evidence/`. The original
public discussion comment is #7802548330 on PR #1098. Its input examples cover
rule IDs 780205/780207 and effects 780244/780246, nested and flat labels, plus
samecase/reverse controls. The archive records the exact compared endpoints:
BEFORE `1e40bc75ac8961c8f5174e39a0794acd00ea228a`, intermediate `661ff79e`, and
AFTER `403d0fd63f1b174999f2ea674e4fc4a8bb213d4e`.

The measured final endpoint is author evidence, not independent verification.
All configurations loaded, but complete ordered retained-message equality was
15/27, versus 6/27 BEFORE; selected-message equality was also 15/27, with
controls 27/27. Twelve residual differences remain across asymmetric and
samecase forward/reverse variants. Do not treat this as full compatibility or
as evidence for the later code checkpoint. Malformed selectors were not measured.
The permanent Rust regression exercises candidate name/value association,
retained message and TX effect order for forward/reverse duplicate headers and
no-match behavior.

Current-head dedicated §6.4 impact assessment and independent review remain
required before merge. See the gap record and PR #1107 for exact scope and limits.
