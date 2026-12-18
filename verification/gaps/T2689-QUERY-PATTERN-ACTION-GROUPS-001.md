# T2689-QUERY-PATTERN-ACTION-GROUPS-001

- Category: semantic difference; status: confirmed, fix in progress; independent confirmation pending.
- Discovery/reproduction: c55a45ed62fbd589c927dbda9f6dbe2d0707fcea. Additional earlier checkout T-2685 verified at 5063f4394f583045b6107d2ec508fe14675c446b; measurements here use assigned baseline only.
- Scope: ordinary positive phase-one ARGS_GET member-name patterns, repeated interleaved versus contiguous query names, with/without absent appended ByMsg member. No chains, multiMatch, body collection, or cross-collection appended-member claim.
- Evidence: `verification/query-pattern-grouping/` contains benign synthetic inputs, complete configurations, native public API client and outputs, failing Rust observations. Native v3.0.17 archive checksum matches Appendix A; pkg-config and runtime identify 3.0.17. No source instrumentation.
- Native trace groups equal names before the next group. Plain Rust trace already agrees; appending absent target incorrectly switches trace to physical arrival order. Native plural name assignment stays on the first match; Rust plain assignment follows each action candidate instead. Singular assignment is candidate-specific. Retained output projection is separately owned by T-2680 and is not this root.
- Regression: ordinary_macro_setvars::query_pattern_grouping. Exact commands and final scope will be recorded with the fix. No closure or independent confirmation claimed.
