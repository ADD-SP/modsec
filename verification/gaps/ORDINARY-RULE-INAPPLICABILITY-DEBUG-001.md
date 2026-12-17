# ORDINARY-RULE-INAPPLICABILITY-DEBUG-001

- Category: missing functionality (diagnostics only).
- Status: bounded implementation; independent review/integration confirmation pending.
- Found at: `38e263ebe1d25c0c4ece2cc1f01225ca5fb36467`, task T-2542.
- Related: HOST-DEBUG-OBSERVATION-001 (parent; remains open), T1314-level-four,
  DEBUG-RESPONSE-PHASES-001. Existing entries were checked before creating this
  distinct configured-inapplicability diagnostic root cause.
- Evidence/input/commands/raw results: `verification/ordinary-rule-processing/`.
- Permanent regression: `message_logging::host_debug::configured_inapplicability`.

## Counterexample and root cause

Two ordinary labeled pass/log rules surround an active fern pass/log neighbor.
`SecRuleRemoveByTag garden` makes the iris/lily rules inapplicable. Unmodified
v3.0.17 public debug level 9 explicitly reports each configured removal, in
rule order around the active rule's result, in all three GET/POST/GET
transactions. The baseline Rust public host debug stream omits these reasons:
compilation discards the inapplicable rules and their diagnostic identities;
its maximum host threshold was Audit (5). Existing matched/missed callbacks,
log delivery and retained messages do not supply this missing debug record.
The raw baseline uses Audit, the highest then-supported host threshold; it is
not a same-numeric-threshold comparison and does not claim otherwise.

## Bounded repair

Retain diagnostic-only ID, phase, configured-removal reason and position during
existing physical removal. Never retain excluded executable rules. The actual
eligibility predicate is unchanged. An optional evaluator diagnostic collector
projects these records around completed ordinary evaluator outcomes. A new
explicit host `RuleProcessing` threshold selects native-equivalent level 9
reason records. Existing Off/Execution/Audit thresholds and supported file
settings (0/4/5), actual logs, retention, and policy behavior are unchanged.
No configured/request label values are rendered by the Rust diagnostic.

The paired tag fixture gives nine equal normalized debug tuples: six configured
skip reasons and three actual match/miss outcomes. Actual log delivery and
retention separately remain two fern records each on both engines and the
baseline. This is author-side evidence, not independent acceptance. Tests also
cover ID/message removal, phases 1/2/3/5, thresholds, all-removed and empty
phases, repeats, engine Off, fresh transaction association, callback unwinding,
load errors and a typed out-of-order connection host call. Source inspection
of released `src/rules_set.cc` supports the ID/message reason variants;
only the tag fixture is paired at runtime in this evidence.

## Limits and safety inventory

This does not implement full native debugging, values/operator tracing,
phase counts, chained/control/multimatch/custom-action rule diagnostics,
connection-phase rule diagnostics, native repeat-evaluation semantics, or
cross-channel callback/debug ordering parity. Configured exclusion combined
with runtime skip/marker controls remains outside this ordinary fixture;
existing compile-time removal/control semantics are not changed here.
Reason selection follows native ID-before-metadata precedence when both apply.
Full parent-gap closure requires broader independent evidence.

Direct and indirect §6.4 inventory: no affected project unsafe object. All
changes are safe diagnostic metadata/collection/dispatch. No native wrapper,
FFI call arguments, resource lifetime, generic bounds, dependencies or unsafe
contract/invariant changes. Tests use only legal public safe host APIs and
synthetic local in-memory garden labels. Native public diagnostics require
only a fixed `garden.debug` filename in script-created private disposable
scratch; no data-directed or external input path, live sink, traffic, official
test input, instrumentation, or native source modification is used.

## Follow-up: cross-channel chronology

The publicly confirmed remaining post-phase replay difference is separately
tracked and boundedly repaired in ORDINARY-DIAGNOSTIC-CHRONOLOGY-001 (T-2554).
See its fresh two-rule before/after evidence; broader parent diagnostic limits
above remain open. Independent confirmation of that repair is pending.
