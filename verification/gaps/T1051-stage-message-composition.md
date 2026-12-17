# T1051 — supplied-stage message fields and composition limits

- **Category/status:** verification projection correctness; synthetic correction in PR #994.
- **Finding:** supplied Rust stage rows retain explicit outcome, host effect, message count, message text, logdata, tags and messages through the ordinary adapter. Nested message entries require recognized, typed retained keys; malformed values are invalid. Ordered/repeated list entries are preserved, not deduplicated. Missing values remain unavailable.
- **Limits:** native stage conversion does not establish equivalent message-field semantics. Thus paired message channels remain unavailable rather than equal/different; no caller-authored fixture authenticates a producer mapping. No producer, engine, corpus, replay, or real suite was run.
- **Evidence:** hand-authored in-memory fruit/pass/log rows composed through both batch adapters and `project_pair`, including repeated, missing, malformed and differing values. Targeted test: `python3 -m unittest verification/reference-regression/test_stage_projection.py`.
