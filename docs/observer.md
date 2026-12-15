# Phase observer

`RuleSet::with_phase_observer` installs a synchronous `Observer`. Events report entry and completion of transaction phases 1–5 (request headers, request body, response headers, response body, and logging), including early response-body exits and logging errors. Completion results are `Continue`, `Intervene`, or `Error`; a repeated phase API call reports that invocation's outcome while rule evaluation remains idempotent. Events preserve processing order and carry no request, response, rule, or log contents.

`Observer: Send + Sync` and one registration is shared among transactions using that immutable ruleset. Synchronize observer-owned mutable state yourself. Callbacks execute synchronously on the processing thread. A callback panic is contained under Rust unwinding and does not affect engine results (panic-abort remains process-fatal). Per-rule tracing and host-side outcome changes are not included.

Run the executable example with `cargo run -p modsec --example observer_phases`.
