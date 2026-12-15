# Phase observer

`RuleSet::with_phase_observer` installs a synchronous `Observer` for request-header phase entry and completion. `Observer: Send + Sync`; the same observer instance is shared by transactions using that ruleset, so protect mutable captured state with a mutex or atomics. Different registrations are independent. Callbacks are read-only and receive only the phase number, boundary, and summary result—not request bytes. Events are emitted in start/finish order on the transaction's processing path. A failed evaluation emits a finished event with `Error`.

The observer also receives `RuleEvent` for ordinary phase-one rules actually evaluated: `rule_id`, final `matched`, and an `intervention` status only when that rule denies. Misses are emitted immediately after predicate evaluation; hits are emitted after actions, with deny hits reported before returning the intervention. Rules bypassed by phase mismatch, removal, skip/skipAfter, or earlier denial produce no event. A condition/operator/action error does not produce a completed per-rule event. Chains are reported as one top-level rule result; this does not expose individual chain links. Other phases and host-side outcome changes after return are not observed. No request bytes are exposed and the observer never re-evaluates rules.

The following example illustrates the typed outcomes (the crate-level Rustdoc contains the compile-tested registration and assertions):

```text
RuleEvent { rule_id: 7001, matched: false, intervention: None } // miss
RuleEvent { rule_id: 7002, matched: true, intervention: Some(403) } // denying hit
```

Borrowed request input remains valid for the transaction lifetime; it need not be `'static`.


Callback panics are contained and ignored under Rust unwinding, preserving evaluation and results. This cannot contain panic-abort builds or process aborts.
