# Phase observer

`RuleSet::with_phase_observer` installs a synchronous `Observer`. Events report entry and completion of transaction phases 1–5 (request headers, request body, response headers, response body, and logging), including early response-body exits and logging errors. Completion results are `Continue`, `Intervene`, or `Error`; a repeated phase API call reports that invocation's outcome while rule evaluation remains idempotent. Events preserve processing order and carry no request, response, rule, or log contents.

The observer receives the existing `RuleEvent` callback for ordinary rules actually evaluated in phases 1–5, including `SecAction`. It can instead override `on_rule_context` to receive `RuleObservation`, which wraps that unchanged payload with the phase and a process-local `transaction_id`. The token correlates callbacks from one transaction, including interleaved transactions sharing one observer; it is not a persistent/request identifier and carries no request data. Each ordinary phase-eligible top-level rule gets at most one event per phase invocation. Misses are emitted immediately after predicate evaluation; hits are emitted after actions, with deny hits reported before returning the intervention. Rules bypassed by phase mismatch, removal, skip/skipAfter, or earlier denial produce no event. A condition/operator/action error does not produce a completed per-rule event. Chains are reported as one top-level rule result; this does not expose individual chain links. `skip`/`skipAfter` and removal suppress events for bypassed rules. Rule events do not report host-side outcome changes, and state-change callbacks are not provided. No request bytes are exposed and the observer never re-evaluates rules.

`Observer: Send + Sync` and one registration is shared among transactions using that immutable ruleset. Synchronize observer-owned mutable state yourself. Callbacks execute synchronously on the processing thread. Callback panics are contained under Rust unwinding and do not affect engine results (panic-abort remains process-fatal).

`on_tx_assignment` reports a successful ordinary literal `setvar:TX.name=value` at the action point. The typed `TxAssignment` includes the process-local transaction token, phase, optional rule ID, normalized lowercase TX name, and assigned bytes. The name and byte slice are borrowed only for the callback; copy them only if retaining them. Callback order follows action execution order. As with other observer callbacks, a panic is swallowed under unwinding and evaluation continues.

This first bounded callback deliberately omits macro-valued assignments, arithmetic setvar, deletion, regex-selected assignments, chain rules, non-TX collections, and mutations through other APIs. It reports neither old values nor unsuccessful attempts. It is transaction-local and is not an audit log.

Example outcomes:

```text
RuleObservation { transaction_id: 42, phase: 1, rule: RuleEvent { rule_id: 7001, matched: false, intervention: None } } // miss
RuleObservation { transaction_id: 42, phase: 2, rule: RuleEvent { rule_id: 7002, matched: true, intervention: Some(403) } } // denying hit
```

Borrowed request input remains valid for the transaction lifetime; it need not be `'static`. Run the executable example with `cargo run -p modsec --example observer_phases`.

Phase boundaries are available through `on_phase_context(PhaseObservation)`, which adds the same opaque `transaction_id` used by rule observations. The additive `Transaction::observer_transaction_id()` accessor lets a host identify that token before callbacks. Existing implementations need no changes: the default context hook calls legacy `on_phase` exactly once. Override the context hook to receive attribution directly. Tokens are process-local correlation values only, not externally supplied identifiers, request IDs, or persistent IDs. For example, see `cargo test -p modsec --test phase_observer_context`.
