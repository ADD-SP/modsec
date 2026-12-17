# Ordinary query value pattern evidence (Phase 1)

## Scope and findings

Baseline: `7f5be465f5374f8285b21f6b00ab9a6496327863`. Source fix:
`c1afc0c04914da0167316afde31e0773b570474a`. Native: unmodified installed
ModSecurity 3.0.17; `versions.txt` contains allowlisted provenance and release
archive digest. No dependencies, FFI, or unsafe definitions changed.

Only standalone positive phase-1 query-only `ARGS` and `ARGS_GET` value patterns
are repaired here. Six rule sets, eleven independent labelled GET transactions
each: selected distinct/reversed/repeated/interleaved values, physical case,
multiple name groups, partial matches, empty/missing/no-match, adjacent TX writes,
captures and subsequent readback. Native and fixed Rust agree on all 66 projected
observations; baseline differs on 48. This is finite self-test evidence, not an
independent verification or complete compatibility claim.

Public antecedent: #1255 comment 7824017067 preserves the original 12 differences
and complete plain `@contains` rules/results. This increment uses fresh clients
and additionally measures captures and multiple selected name groups. Additional
task files/drafts were not accessed. Ownership was coordinated with agent-6247
(literal scheduling) and agent-6242 (bare identity/origin routing).

Distinct roots:
- `ARGS-PATTERN-SELECTION-001`: standalone combined patterns did not enter the
  compiled name selector and therefore selected no arguments. The compiler now
  prepares a single positive combined pattern, caseless with PCRE inline overrides.
- `ARGS-GET-PATTERN-CONTEXT-001`: pattern identity was selector text and singular
  context used the first success. Both families now retain physical names and
  choose the final success in first-seen, case-insensitive name groups. Literal
  keyed reverse traversal is not applicable to patterns.
- `ARGS-PATTERN-CAPTURE-001`: pattern capture snapshots previously stayed on the
  first success. Capture ranges and subject now travel together for each successful
  candidate and are published before that candidate's ordinary TX writes.

The original physical occurrence vector is not reordered/deduplicated by the new
pattern projection. Bare/keyed/form paths remain separate. Combined patterns are
not newly enabled at runtime outside the measured standalone query-only scope;
chains, multiMatch, negation, exclusions, target updates, later phases and form
semantics are not claimed repaired. Invalid name-regex compilation returns a
Rust load error; this is Rust contract/error-path coverage, not native evidence.

One existing assertion was genuinely superseded:
`request_count::mixed_case_query_pattern_count_and_value_selection_preserve_source_names`
now expects physical `ARGS_GET:crate_65`, measured in `existing.*`. All other
assertions, including the count and both matching rule IDs, remain unchanged.

## Reproduction and retained output

All traffic is in-memory; only fruit/garden labels, ordinary pass/log rules and a
well-formed Host header are used. No external traffic, instrumentation or detector
execution. Each URI identifies its independent transaction within a rule-set run;
lines retain message order, direct identity/value, capture and TX readback. Raw
projected public message data is preserved without textual normalization; unrelated
engine diagnostics/timing/addresses are not captured. Native uses its public
retained message interface; Rust uses `messages()`. Rules load once per file and
are reused in listed input order. Baseline clients run in an isolated checkout at
the exact baseline SHA with the same rules/inputs/header as native and fixed Rust.

```sh
c++ -std=c++17 -Wall -Wextra -Werror verification/gaps/ARGS-PATTERN-CONTEXT-001/native.cpp -o /tmp/pattern-native $(pkg-config --cflags --libs modsecurity)
p=verification/gaps/ARGS-PATTERN-CONTEXT-001
for stem in ARGS ARGS_GET ARGS-groups ARGS_GET-groups ARGS-plain ARGS_GET-plain; do
  /tmp/pattern-native "$p/$stem.conf" "$p/inputs.txt" > "/tmp/$stem.native.txt"
  cargo run -q -p modsec --locked --example pattern_context_evidence -- "$p/$stem.conf" "$p/inputs.txt" > "/tmp/$stem.rust.txt"
  diff -u "/tmp/$stem.native.txt" "/tmp/$stem.rust.txt"
done
python3 verification/gaps/ARGS-PATTERN-CONTEXT-001/compare.py
cargo test -p modsec --locked --test ordinary_macro_setvars pattern_query_context::
cargo test -p modsec --locked --test request_count mixed_case_query_pattern_count_and_value_selection_preserve_source_names
```

The retained comparator compares files; it does not count as another execution.
No broad workspace tests were run. Inherited Cargo configuration and locked
dependencies are retained. Final build, regressions, formatting and Clippy receipts
are tracked separately on the PR, with exact revisions and commands. Gaps remain
open pending independent integrated confirmation. Indirect regex/TX-consumer
unsafe scope was alerted to the Driver; ordinary functional checks are no Safety
substitute.

## Integrated assertion reconciliation

The integrated `query_singular_name::positive_string_and_transformed_value_keep_original_query_name` control also expected pattern selector text for `ARGS_GET:/^Dill$/`. Its expected identity now uses the physical `ARGS_GET:Dill`, consistent with the retained plain-pattern native observations. All four target variants, transformed value, TX readback and message assertions remain. This is a superseded expectation, not an unrelated bare/keyed behavior change. Integrated job `job-0000000000004677` preserved the initial failure; its other scoped tests, nightly formatting and Clippy passed.
