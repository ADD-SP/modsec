# INTERIOR-MULTIMATCH-001

- Category: semantic difference; status: corrected locally in the measured scope,
  independent integrated confirmation pending (not closed).
- Task: T-2505. Discovery: shared chained_rules suite's ignored interior-member
  witness; confirmed afresh using only the ordinary fixtures below.
- Confirmed baseline: a5083b7ec9ba5b1d529ffb7740d8057956d6d4c7.
- Scope: positive single literal-key ARGS_GET interior members with multiMatch,
  ordinary string/regex matching, transformations, TX writes, optional capture,
  pass/log, and an ordinary later gate.

## Reproduction and observations

The adjacent directory contains all four complete rule inputs, the native public
API harness, raw stdout/stderr, environment/version information and the failing
Rust baseline output. Only local synthetic Pear/pear/PEAR/Plum query data is used.
No instrumentation, detectors, security-policy examples, external traffic,
official test alteration, hidden inputs, or randomized acceptance is involved.
Native is installed unmodified ModSecurity 3.0.17; the Appendix A release archive
hash is recorded in environment.txt. Inherited Cargo flags are not overridden.

With rules.conf and /fruit?fruit=Pear&gate=open, native retains two empty
starter-owned records, then the completed parent's record and a later ordinary
readback with n=2;path=/Pear/pear;child=1. Rust previously wrote n=1. With a
closed later gate native still writes both rounds and retains both empty records,
but does not execute the gate's write or retain a completed parent record.
Repeated physical query values run in reverse lookup order, with forward changed
transformation rounds inside each value: Pear followed by pear in the input
produces /pear/Pear/pear. Adjacent unchanged rounds contribute once. A changed
round returning to an earlier value contributes again.

The prior evaluator applied one interior TX action list and deferred all retained
messages to whole-chain completion. The correction suspends the same predicate
iterator, commits only this interior member's owned round snapshots, then resumes
the later gate. Earlier chain contexts are restored without replaying their
actions. Parent completion remains distinct from early starter commits (#1186,
#1202). Only ordinary TX assignments and captures use this early round dispatch;
existing adjacent action dispatch is preserved. Chain assignment observer events
retain their member position instead of becoming standalone assignment events.

## Permanent checks

The shared chained_rules test binary includes module interior_multi_match:

- ordinary_interior_rounds_survive_later_gate_and_keep_parent_completion;
- interior_captures_are_published_before_later_gate;
- interior_changed_round_can_return_to_an_earlier_value;
- multiple_interior_members_commit_only_their_own_rounds;
- interior_round_writes_keep_chain_observer_position.

Four fixtures each run eight ordered fresh transactions: one/multiple outcomes,
open/closed later gate, repeated physical occurrences, identity transformation,
ordinary nonmatching fruit, and fresh repetition. Assertions compare every
ordered retained (rule_id,message,logdata), host TX readback including captures,
and all five phase outcomes. The observer test checks two ordered literal writes (macro RHS is outside the
existing observer contract).
The pre-existing ignored explicit-member-metadata witness is preserved unchanged;
this report does not validate its old expectations or claim to resolve all
explicit member-ID/message semantics.

Reproduce from the repository root:

```sh
c++ -std=c++17 -Wall -Wextra -Werror verification/gaps/INTERIOR-MULTIMATCH-001/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/interior-native
for name in rules capture return two; do
  /tmp/interior-native verification/gaps/INTERIOR-MULTIMATCH-001/$name.conf
done
cargo test -p modsec --test chained_rules interior_multi_match --locked
cargo test -p modsec --test chained_rules --locked
cargo test -p modsec --lib method_fact_observation_preserves_the_phase_one_example_across_transactions --locked
```

Native stdout contains public retained messages and phase returns/intervention.
Empty message/data fields map to Rust None; no other semantic normalization is
used. Nondeterministic native stderr is preserved but is not an equality oracle.
Build, regression, formatting and Clippy checks are recorded separately on the PR.

## Limits and section 6.4 inventory

This is finite ordinary compatibility QA, not proof of full compatibility.
No audit serialization, error-log delivery equivalence, explicit member metadata,
negative operators, selector unions, other scalar/collection families, arbitrary
non-TX effects, or random acceptance is claimed. Integration confirmation remains
the Driver's independent follow-up.

Only safe evaluator scheduling and safe regression code change. No project
unsafe fn/method/block/impl, FFI wrapper, public contract, generic bounds,
dependency or resource-lifecycle invariant is added or changed, directly or
indirectly. Existing operator and transformation evaluation receives the same
legal input subjects; the change replays owned snapshots through safe TX state
and retained-message operations. No affected section 6.4 object was identified;
this inventory is not a substitute for Safety review where applicable.

## Structured-channel follow-up

INTERIOR-STRUCTURED-CALLBACK-2541 tracks the separately confirmed missing
structured delivery of empty interior query-round messages and the retained
host-channel projection. It preserves these callback-free legacy assertions.
Its reconstructed public fixture does not reproduce the original report's
callback-dependent native retention claim; that validation discrepancy remains
explicit rather than changing this record's measured expectations.

## Terminal scope extension (T-2559)

See [TERMINAL-QUERY-ROUNDS-2559](TERMINAL-QUERY-ROUNDS-2559.md) for the public
#1227 cases 1/2 terminal residual, original printed input, fresh reductions and
both observations. This is associated with this member-round scheduling root
cause rather than counted as a new unrelated gap. Interior regressions remain.
Standalone message scheduling is separately assigned to T-2560.

## Layered public follow-up (T-2582, 2026-12-17)

Retain this broader record **open with limits**; the linked receipts do not enumerate independent confirmation of every earlier member/effect variant. Do not collapse its root-cause history into a blanket message-delivery closure. Public #1227 [7820582525](https://github.com/ADD-SP/modsec/pull/1227#issuecomment-7820582525) confirms the original corrected minimal interior stream at main `029c38c1a8ea14c5784d2d21f04437e06ff6f96d`, while discovering distinct terminal/ordered-delivery residuals. #1231 [7821046088](https://github.com/ADD-SP/modsec/pull/1231#issuecomment-7821046088) confirms the bounded terminal extension at `cd9d479feb2ea2ac08109d537347b224831c03c9`; #1232 [7821870830](https://github.com/ADD-SP/modsec/pull/1232#issuecomment-7821870830) adds finite standalone/composed controls at `5590e8479c82f6a1d4ad59ac2207a97659e7f812`. The narrower linked records now carry their own scoped closure decisions and permanent-regression citations. Earlier explicit-member-metadata and arbitrary non-TX limits remain; no tests/assertions changed. See [layered note](../../docs/ordinary-delivery-compatibility.md).
