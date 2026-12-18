# MEMORY-DEBUG-SETVAR-RESULT-001

- Category: semantic difference (missing ordinary debug result).
- Status: bounded fix implemented; independent confirmation pending.
- Found at: `74714e10bf067f24efd3fb364777d8e05226130b`, T-2622.
- Counterexample/input: `../memory-garden-debug/garden.conf`.
- Evidence: `../memory-garden-debug/{native.out,rust-before.out,rust-after.out}`.
- Regression: `message_logging::memory_garden`.

Native released 3.0.17 emits level-4 rule results for a matching or missing
ordinary method rule containing `setvar`, followed by phase-two TX readback.
The old Rust debug eligibility predicate allowed only `pass` actions, hiding
both match and miss results for the assignment rule, despite actually executing
it. The readback result was already present. This is not a numeric-option
loading discrepancy or an observer-only synthetic effect.

Allow `SetVar` alongside `Pass` in the existing ordinary-rule result eligibility
predicate. Do not change evaluation, action execution, user rule observers,
server delivery, file selection, or errors. Chain/multiMatch/standalone and
other action families remain excluded. This generalizes across collection
assignments, rather than recognizing garden inputs, IDs, or labels.

Fresh independent transactions GET/POST/GET show two successes, two misses,
then two successes, with no TX state leakage. Default and level 0 have no native
memory debug calls; level 4 and 9 have both results, in phase/rule order and
before their respective server messages. Rust preserves the same normalized
result subset and transaction association. Native text is normalized from
`(Rule: ID) Executing operator ...` plus the subsequent `Rule returned 0/1.`;
no missing events are synthesized from server messages. Host tokens map by
transaction ordinal, not by method (the two GETs are separate).

This is a bounded fix, not full debug equivalence. Native constructor/URI,
operator, action, value and logging diagnostics are broader; Rust phase-finished
and message-retained summaries are Rust-specific and not native requirements.
See the bilingual reproduction report for commands and limits. Parent
HOST-DEBUG-OBSERVATION-001 remains open for broader omissions.

Direct/indirect §6.4 inventory: no affected unsafe object. Only the safe
post-evaluation debug eligibility predicate changes. No native wrapper calls,
arguments, resource lifetimes, generic bounds, trait guarantees or dependency
invariants change. Dependencies and lockfile are unchanged.
