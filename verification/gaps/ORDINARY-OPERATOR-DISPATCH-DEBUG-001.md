# ORDINARY-OPERATOR-DISPATCH-DEBUG-001

- Category: missing functionality; T-2665.
- Status: bounded implementation; independent confirmation pending (not closed).
- Found at: `e455c3896d8676feff5e6739f4a260fa61b47024`.
- Related: HOST-DEBUG-OBSERVATION-001, ORDINARY-DIAGNOSTIC-CHRONOLOGY-001.
- Evidence: `verification/operator-dispatch/`, fresh garden-only public clients.

The pristine Appendix A native logger emits level-4 operator-entry records
before outcomes and actual log delivery, even for an absent literal TX target.
The baseline Rust host stream reports outcomes but no operator entry or
ordinary operator/selector context. Raw before/native/after evidence is retained.
The minimal distinguishing rule is the REQUEST_METHOD rule in garden.conf;
TX whole/literal/absent and a downstream witness establish related scope.

Root cause: the evaluator's live RuleDebugTrace only handles removals,
unconditional execution, and completed results. The repair emits one entry
at actual ordinary condition entry, after runtime skipping/removal and before
resolution/transformations/operator calls. It is not a per-candidate trace or
claim that a predicate ran when selection is empty. Outcomes/actions are unchanged.

Scope: non-chain, non-multiMatch pass/SetVar rules with a single REQUEST_METHOD
or REQUEST_URI target, elementary literal TX target (no added targets), or one
whole TX projection. Level 4, shared host/file filtering and unwind containment.
Metadata contains phase, rule ID, operator kind, static target family, selection
kind, configured operand length and literal/dynamic classification, and negation.
It never copies request values, TX keys/values, configured operand text, or
expanded operands. Native wording/value-level diagnostics are not replicated.
Other selectors/actions/chains/multiMatch remain outside this bounded repair.

No dependencies, unsafe code, FFI calls, signatures, native call arguments,
resource lifetimes, generic bounds or native wrapper invariants are modified.
Direct and indirect affected project §6.4 object inventory: empty; this adds
safe metadata formatting and existing safe diagnostic dispatch only. This is
not safety clearance for unrelated existing wrappers.
