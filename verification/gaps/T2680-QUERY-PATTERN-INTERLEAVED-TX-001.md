# T2680-QUERY-PATTERN-INTERLEAVED-TX-001

- Category/status: observed semantic difference; open, independent confirmation pending.
- Discovery baseline: `194a6a9220123d562d50b0b95897dc3f5bf896ce`.
- Scope: ordinary original positive phase-one ARGS_GET pattern, target update by message appending absent query member, and interleaved repeated physical keys.
- Input: `verification/evidence/T2680-pattern-retained/inputs/varied.conf`, URI `/grove?fern_a=pear&fern_b=plum&fern_a=pear`.
- Native v3.0.17 TX witness: `3|ARGS_GET:fern_b|seed/ARGS_GET:fern_a/ARGS_GET:fern_a/ARGS_GET:fern_b`.
- Baseline and T-2680 fixed Rust TX witness: `3|ARGS_GET:fern_a|seed/ARGS_GET:fern_a/ARGS_GET:fern_b/ARGS_GET:fern_a`.
- Evidence and command: `verification/evidence/T2680-pattern-retained/REPORT.md`, `before/interleaved-tx.txt`, `after/varied.txt`; fresh author public C++ and Rust clients supplied beside them. Baseline independently rebuilt by the author in the scratch container after restoring the baseline evaluator (not independent confirmation).
- Root-cause boundary: per-candidate TX scheduling uses encounter order instead of grouping repeated names; distinct from T2202-BYMSG-PATTERN-METADATA-001's retained-text context projection. T-2680 repairs the retained/callback singular context but deliberately does not change action replay or claim this separate behavior fixed.
- Driver notified for follow-up assignment. No security probing, malformed inputs, cross-collection append or official source instrumentation.
