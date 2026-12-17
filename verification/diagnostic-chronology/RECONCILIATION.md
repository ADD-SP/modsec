# Mainline reconciliation

Merge blocker: merger requested assessment of #1154 bare-name context ordering
against this PR's live diagnostic dispatch. Imported main
`1aecb789e298e4276db34a365a5c678b9045542d` using `merge_base`.
The sole textual conflict was the adjacent obsolete `mod header_bridge;` and
new shared diagnostic writer at the end of lib.rs. Main deletes the bridge;
resolution deletes its declaration and retains the writer unchanged.

Bare-name grouping changes singular context selection and candidate action
order, not executable rule order. `RuleDebugTrace::before_rule` still consumes
removed metadata at executable rule boundaries. The successful evaluation
trace remains after the rule callback and before actual message delivery;
nonmatch evaluation remains before the rule callback. Grouping does not call
the trace, change its cursor, or add a delivery. Main's retention changes are
kept, not reverted. Main's existing bare-name integration tests continue to
cover action replay effects separately.

The new grouped test
`diagnostic_chronology::bare_name_grouping_preserves_rule_boundary_chronology`
uses interleaved `Nectarine,nashi,nectarine` names. It asserts the grouped
singular context (`ARGS_NAMES:nashi=nashi`), exact callback/diagnostic/delivery
order bracketed by removed rules, one retained delivery, nonmatch continuation,
repeat logging idempotence, and populated/empty/populated transaction isolation.
It intentionally uses ordinary pass/log actions: the diagnostic eligibility
predicate excludes setvar actions. An initial development fixture with setvar
correctly emitted no evaluation diagnostic; the fixture was corrected to the
declared ordinary scope, keeping the full chronology assertion. No existing
assertion or eligibility predicate was weakened.

No new dependencies or production behavior beyond merging main and resolving
the obsolete module declaration. Direct/indirect §6.4 affected inventory for
this PR remains zero: diagnostic writes and the new regression do not change
unsafe/FFI contracts, arguments, ownership, concurrency, or lifetimes. Main's
separately reviewed bridge removal is retained. Native diagnostic pairing and
remaining limitations in the original report are unchanged; this interaction
test is Rust integration evidence, not a new claim of native action parity.
