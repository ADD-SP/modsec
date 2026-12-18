# ORDINARY-OPERATOR-RENDERING-001

- Category: missing functionality; T-2686.
- Status: bounded implementation; independent confirmation pending (not closed).
- Discovery SHA: `5063f4394f583045b6107d2ec508fe14675c446b`.
- Related: ORDINARY-OPERATOR-DISPATCH-DEBUG-001; HOST-DEBUG-OBSERVATION-001.
- Evidence: `verification/operator-rendering/`; fresh inert synthetic inputs only.

The pristine Appendix A v3.0.17 public API produces level-4 operator-name,
configured operand/selector and actual condition-result records. Baseline Rust
only produces category/length metadata and aggregate non-chain outcomes.
A single ordinary REQUEST_METHOD streq condition distinguishes the versions;
the retained fixture also covers phrase/equality, matched/unmatched conditions,
inert chain reachability, static and expanded labels, repeated fresh transactions,
and phase-one/two order. No detector/security contexts, original suite inputs,
network traffic, source instrumentation or untrusted output were used.

Root cause: the diagnostic projection intentionally discarded configured text
and only diagnosed top-level ordinary outcomes. The repair emits configured
operator context at reached leaf-condition entry and the actual completed leaf
boolean at return. No second operator invocation, fixture recognition, invented
error result or change to dispatch/actions is used. Existing aggregate events
remain available; the new records are separately named operator_call/result.

Scope: non-multiMatch RequestVariables streq/pm/eq conditions whose parent
actions are pass/SetVar, including chain leaves. Host Execution/Audit/RuleProcessing
and file level >=4 use the existing shared sink filtering. Configured text is
Debug-escaped, so records remain single-line; subject bytes, expanded operands,
message/tag contents and detector paths are not copied. Entry includes empty
selection and is not a per-candidate predicate-call assertion.
Native child rule 0 maps to the compiled starter association plus member index.
Other operators/conditions/actions and full native event wording remain open.

Permanent grouped regressions: message_logging::operator_rendering; existing
file/host exact-stream assertions are extended, not removed. Fresh raw before,
native and after evidence, threshold controls and 34 normalized ordered records
are preserved. Independent confirmation remains pending. Author checks are
recorded separately in the evidence README/PR.

§6.4 affected direct/indirect inventory: empty. Only safe diagnostic formatting
and safe dispatch are added; no unsafe blocks/functions/impls, FFI wrappers,
native call arguments, contracts, lifetimes, bounds or dependencies change.
This is a scoped inventory, not safety clearance for existing unrelated code.
