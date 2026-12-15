# Phase observer

`RuleSet::with_phase_observer` installs a synchronous `Observer`. Events report entry and completion of transaction phases 1–5 (request headers, request body, response headers, response body, and logging), including early response-body exits and logging errors. Completion results are `Continue`, `Intervene`, or `Error`; a repeated phase API call reports that invocation's outcome while rule evaluation remains idempotent. Events preserve processing order and carry no request, response, rule, or log contents.

The observer also receives `RuleEvent` for ordinary phase-one rules actually evaluated: `rule_id`, final `matched`, and an `intervention` status only when that rule denies. Misses are emitted immediately after predicate evaluation; hits are emitted after actions, with deny hits reported before returning the intervention. Rules bypassed by phase mismatch, removal, skip/skipAfter, or earlier denial produce no event. A condition/operator/action error does not produce a completed per-rule event. Chains are reported as one top-level rule result; this does not expose individual chain links. Other phases and host-side outcome changes after return are not observed. No request bytes are exposed and the observer never re-evaluates rules.

`Observer: Send + Sync` and one registration is shared among transactions using that immutable ruleset. Synchronize observer-owned mutable state yourself. Callbacks execute synchronously on the processing thread. Callback panics are contained under Rust unwinding and do not affect engine results (panic-abort remains process-fatal).

Example outcomes:

```text
RuleEvent { rule_id: 7001, matched: false, intervention: None } // miss
RuleEvent { rule_id: 7002, matched: true, intervention: Some(403) } // denying hit
```

Borrowed request input remains valid for the transaction lifetime; it need not be `'static`. Run the executable example with `cargo run -p modsec --example observer_phases`.
