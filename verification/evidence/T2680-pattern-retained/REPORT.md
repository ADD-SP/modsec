# T-2680 original-pattern retained singular metadata

## Scope and reproduction

Author measurements only; independent confirmation remains pending. All inputs are
local inert plant labels. No external requests or security/detector cases.
Reproduction baseline: `194a6a9220123d562d50b0b95897dc3f5bf896ce`.
Additional-task baseline checkout T-2678 was verified at that same SHA.
Production fix first committed as `b1022b5d1`; checkpoint `b65f932cc973e142877ef2bf2bad2cf8c9426130`.
Later edits only extend tests and document/compact the evidence.

Public clients are authored here: `native.cpp` and `client.rs`.
The latter is copied temporarily into the existing modsec examples directory by
`run.sh`, then removed. No official source instrumentation or adapter patches.
Commands:

```sh
verification/evidence/T2680-pattern-retained/run.sh /tmp/t2680-paired
# For varied-value and interleaved duplicate controls:
cp verification/evidence/T2680-pattern-retained/client.rs crates/modsec/examples/t2680_client.rs
/tmp/t2680-native verification/evidence/T2680-pattern-retained/inputs/varied.conf '/grove?fern_a=pear&fern_b=plum'
cargo run -q -p modsec --example t2680_client --locked -- verification/evidence/T2680-pattern-retained/inputs/varied.conf '/grove?fern_a=pear&fern_b=plum'
rm crates/modsec/examples/t2680_client.rs
```

The complete matrix is 3 selector configurations x 8 ordinary transactions.
`before/matrix.txt` and `after/matrix.txt` preserve each full physical rules path,
URI, raw native/Rust output and projected diff. Source and full rules are retained
beside this report. Six before cases differ; all 24 after cases have equal
callback and retained rows. Accept/load and phases complete in all cases:
native phase return 1 means success; Rust Continue means success without
intervention. No timestamps/IDs are captured; comparison keeps message labels,
logdata, delivery order and later phase witness unchanged. Rust-only host
readback is retained separately in raw output. Native TX observations use the
later rule's TX witness, not private state.

Small original reproducer: literal.conf, `/grove?fern_a=pear&fern_b=pear`.
Native retained/callback logdata is
`ARGS_GET:fern_a|ARGS_GET:fern_b|pear|pear`, while baseline Rust used
`ARGS_GET:fern_a|ARGS_GET:fern_a|pear|pear`.
Both already had TX witness
`2|ARGS_GET:fern_b|seed/ARGS_GET:fern_a/ARGS_GET:fern_b`.
Reverse URI order swaps the corresponding physical names. Absent pattern update
has the same difference. Original-only (no update), one successful field,
nonmatching neighbor, matching appended targets, duplicate occurrences, misses
and empty query are adjacent controls. Existing single-original/added-only
regressions remain enabled. The existing empty-update syntax error regression
remains enabled; no malformed-regex control was attempted.

## Root cause and design

Candidate identity projection fixed by #1278 is correct. However, target-update
rules still fall back to the first scalar condition context for retained text
when no appended candidate matches. That is not the final dictionary context
used by an original positive query pattern. Per-candidate TX replay already
uses the successful context list.

The fix derives a separate retained-text context for ordinary positive
phase-one original ARGS_GET pattern selectors with target updates. Prefer a
successful appended candidate; otherwise select the final dictionary-ordered
successful candidate using the existing name-group projection. Do not mutate
selector text, candidate enumeration, scalar condition state, captures or
action replay. Name/value are carried as a paired context, never reconstructed
by matching values. Both retained message and logdata consumers share this
context, and callback delivery receives that retained record.

Permanent regression is grouped in the existing message_logging target:
`matched_vars_names_message::original_query_pattern_retains_final_name_without_changing_tx_replay`.
It tests both URI orders, no update/literal/pattern update, decoded names,
duplicate occurrences, one match, misses, empty query, successful append,
unequal matched values, direct TX readback, later TX consumers and callback vs
retained equality. Adjacent original-pattern error and single-match tests are
not removed or weakened.

## Reference provenance and configuration

- Appendix A tar SHA256 verified:
  f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
- Compared 1,449 distributed C/C++ source/header files in the installed source
  directory against the verified archive: zero changed files.
- pkg-config modsecurity: 3.0.17; runtime whoAmI:
  ModSecurity v3.0.17 (Linux).
- C++ client loads /usr/local/lib/libmodsecurity.so.3 via the normal linker.
- g++ Debian 14.2.0-19; rustc 1.100.1 (20ddd0171); cargo 1.100.1.
- Reference configuration has PCRE2 10.46, libxml2 2.9.14, YAJL 2.1.0.
  Only query and TX rules used; no body processor or persistent storage used.
- Rust uses the checked-in Cargo.lock and inherited Cargo settings. No new or
  upgraded dependency, API, build flag, or FFI binding.

## Checks

Each command is tracked separately; output is preserved as a narrow check artifact.
No workspace-wide/unqualified suite, official test archive, or detector test run.

- `cargo test -p modsec --test message_logging --locked original_query_pattern`:
  3 passed after first implementation.
- `cargo test -p modsec --test target_update --locked`: 114 passed.
- `cargo test -p modsec --test message_logging --locked matched_vars_names_message`:
  7 passed (includes prior single-match/error tests and new regression).
- `cargo test -p modsec --lib --locked method_fact_observation_preserves_the_phase_one_example_across_transactions`:
  1 passed (§2.1 GET/POST/GET).
- `cargo +nightly fmt --all -- --check`: passed.
- `cargo clippy -p modsec --all-targets --locked -- -D warnings`: initial
  test-only type-complexity failure, fixed with a named alias; rerun passed.
- Genuinely clean locked production build:
  `cargo rustc -p modsec --lib --locked -- -D warnings` passed.
  Fresh clean=true container, no preheat/shared sccache, untouched empty target.
  Container baseline was the stated SHA; only evaluate.rs was copied from the
  checkpoint. Cargo.lock and all other production source remain identical.
  Artifact 66869fd6-3bb6-497a-b9a3-3647e63996b0
  SHA256 4cfc3acfe1b743236eb4b6fbb6c932a85a9ac90c93ef52e3ed58f0ca67876214.
  evaluate.rs SHA256:
  4a6b177c7f5321e1e1f30fc97fe908b1fa18b947a899bf520a0a47376f228ae0.

## Adjacent limitation, separate root cause

`after/varied.txt` preserves three extra ordinary regex controls. Distinct-name
forward/reverse cases agree fully. Interleaved duplicate keys expose a separate
pre-existing TX replay-order difference: native groups a,a,b; Rust uses a,b,a.
The corrected retained/callback singular metadata agrees (b/plum).
`before/interleaved-tx.txt` remeasures the same TX difference on the unchanged
baseline in the scratch container. This is registered separately as
T2680-QUERY-PATTERN-INTERLEAVED-TX-001, not presented as fixed or compatible.
No change to action replay is included in this retained-text fix.
Unsupported cross-collection append is outside this PR.

## Affected-object inventory (facts, not safety clearance)

Changed safe object: `modsec::evaluate::request_headers`.
Reused safe helper: `modsec::evaluate::bare_name_context_indices`.
Indirect safe consumers include
`modsec::state::TransactionState::{set_matched,set_plural_matched,expand_message_with_global,expand_logdata_for_rule}`,
retained message construction, observer delivery, action expansion and TX readback.
No unsafe function/block/impl, FFI contract, pointer/lifetime invariant, native
source or dependency changes. Existing arbitrary TX data may eventually be read
by the FFI-backed operator wrappers `modsec::detector::{detect_sqli,detect_xss}`
and extern declarations `{modsec_detect_sqli,modsec_detect_xss}`; Driver notified
of this indirect dataflow. Those are not invoked by this author's functional
tests and no safety conclusion is claimed. Reviewer/Merger must assess exact
published head and applicable independent evidence.
