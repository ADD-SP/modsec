# Custom operators

Register synchronous byte-oriented `Operator` implementations in an `OperatorRegistry` supplied to `Engine::load_with_operators`. Implementations are retained by the compiled immutable ruleset and must be `Send + Sync`. `evaluate` remains the legacy required hook returning `OperatorError`.

To preserve an arbitrary provider error type through transaction execution, override `try_evaluate` and return `OperatorFailure::new(cause)`. Execution reports `TransactionError::OperatorFailure`; the `std::error::Error::source` chain can be downcast to the concrete cause. The failure aborts rule evaluation rather than acting as a non-match or success. Existing implementations using only `evaluate` retain the legacy `TransactionError::Operator` variant and behavior. This Rust extension makes no native registration-equivalence claim.

See the executable API example on [`Operator`](../crates/modsec/src/extension.rs).
