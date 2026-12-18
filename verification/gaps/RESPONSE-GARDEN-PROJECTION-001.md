# RESPONSE-GARDEN-PROJECTION-001

- Category: semantic difference (two adjacent response metadata causes).
- Status: fixed by author; open pending independent/integrated verification.
- Discovered revision: 36be02a8c3dd236da51573494dfbdcc0ef0a06e1.
- Task: T-2639; scope: ordinary positive response header values/NAMES direct
  patterns and count metadata, phases 3/4/5, message delivery and later TX reads.
- Evidence: ../response-garden/README.md; paired before/after streams; minimized/
  contains actual one-rule/one-transaction public-client counterexamples.
- Expected: native full response dictionary selects X-Garden in the minimized
  direct record; count name is RESPONSE_HEADERS_NAMES:regex(^X-).
- Actual before: Rust selects X-Plant; count name retains slash syntax.
- Cause/fix: project the complete physical response dictionary before filtering
  successful contexts; extend existing regex count-name formatting to response
  families. No logger, query/form, dependencies, FFI or unsafe changes.
- Regression: request_fields::response_garden module; exact native message/data
  expectations, TX readback, isolated reuse, boundary absence/empty, structured
  pattern errors. The two causes remain separately minimized and traceable.
- Fix revision: first implementation checkpoint for T-2639 (Git history).
- Independent conclusion: pending; do not close on author self-checks.
