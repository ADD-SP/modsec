# T1051 — supplied-stage message fields and composition limits

- **Category/status:** verification projection correctness; synthetic correction in PR #994.
- **Finding:** supplied Rust stage rows retain explicit outcome, host effect, message count, message text, logdata, tags and messages through the ordinary adapter. Nested message entries require recognized, typed retained keys; malformed values are invalid. Ordered/repeated list entries are preserved, not deduplicated. Missing values remain unavailable.
- **Limits:** native stage conversion does not establish equivalent message-field semantics. Thus paired message channels remain unavailable rather than equal/different; no caller-authored fixture authenticates a producer mapping. No producer, engine, corpus, replay, or real suite was run.
- **Evidence:** hand-authored in-memory fruit/pass/log rows composed through both batch adapters and `project_pair`, including repeated, missing, malformed and differing values. Targeted test: `python3 -m unittest verification/reference-regression/test_stage_projection.py`.

## Follow-up: symmetric nested-shape validation (T-2038)

The supplied-data regression reported that `tags=[7]` and `messages=[{"message": 7}]` were marked `different` when malformed on Rust, while the same malformed native-side value was rejected. The original reported example used valid opposite-side tags `['pear','pear','plum']` and nested message values; malformed Rust `tags=[7]` / `messages=[{'message':7}]` yielded measured counts 9 rather than the native-malformed count 8. This was a projection contract asymmetry, not producer evidence.

`project_pair` now applies list-item and nested-message validation independently to both operands (including exact string checks, which reject booleans as numeric values); invalid values do not contribute to measured field counts. Validation is field-local: a valid sibling still contributes. `assemble_summary` is exercised on the actual projection output. Existing unavailable/missing behavior and ordinal binding remain unchanged. Ordinary `ClientObservation.stage_record` omitted metadata is a separate limitation and remains explicit.

Scope is synthetic, in-memory, hand-authored fruit-label observations only. No producer, policy, corpus, fixture search, batch runner, engine, suite, hooks, instrumentation, traffic, security testing, or vulnerability work; no producer meaning or phase equivalence inferred. This is a critical-tool KAT and makes no broader correctness claim.
