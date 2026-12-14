# Phase observer

`RuleSet::with_phase_observer` installs a synchronous `Observer` for request-header phase entry and completion. `Observer: Send + Sync`; the same observer instance is shared by transactions using that ruleset, so protect mutable captured state with a mutex or atomics. Different registrations are independent. Callbacks are read-only and receive only the phase number, boundary, and summary result—not request bytes. Events are emitted in start/finish order on the transaction's processing path. A failed evaluation emits a finished event with `Error`.

This initial component observes request-header phase boundaries and final outcome category only. Per-rule match/skip/action notifications, other phase notifications, and host-side outcome changes after return are not implemented yet. It does not re-evaluate rules.

See the crate-level Rustdoc example for a compilable registration example. Borrowed request input remains valid for the transaction lifetime; it need not be `'static`.


Callback panics are contained and ignored under Rust unwinding, preserving evaluation and results. This cannot contain panic-abort builds or process aborts.
