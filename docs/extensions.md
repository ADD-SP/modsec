# Rust extensions

The Rust extension API is configured on `EngineConfig` and is synchronous. A registered scalar `Variable` can be referenced in a direct rule's ordinary retained `msg` and `logdata` as `%{NAME}`, even when it is not a rule target. The compiled rule retains the registered provider binding; each matching transaction resolves it against that transaction's request and public `ExtensionContext`. Provider errors are returned as typed transaction errors and retain their source. Missing values expand to empty text; a present empty scalar also contributes empty text.

Registered-variable interpolation is consumer-specific: do not infer support in every macro, rule, or chain position. Existing native macros, targeted registered-variable consumption and `MATCHED_VAR` keep their existing resolution behavior. Register names through the existing variable registry; do not use this feature as a substitute for engine transaction state.

See `examples/registered_variable_logdata.rs` and `tests/grouped_sources/registered_variable_logdata.rs` for a complete local example and regression test. No native extension API equivalent is provided.

### Registered scalar in ordinary messages (bounded increment)

A matched, non-chain rule's ordinary `msg` template can expand a registered bare scalar such as `FRUIT`; the value is resolved only after the rule matches. The provider must return zero or one unkeyed value. Absence expands to empty text, an explicitly empty value remains a successful empty value, and multiple or keyed values produce a typed transaction error. Provider errors remain typed errors. Message callbacks using byte metadata observe the same retained bytes as the saved message; invalid UTF-8 is not normalized. Updated message templates follow the same rule. This retained-message route is for non-chain rules and does not add registered-provider expansion to chain-message consumers. Native built-in macros remain supported independently; the Rust provider is not a native extension claim.

### Registered variables in TX assignment values

For an ordinary non-chain rule or `SecAction`, a registered value may be used as the complete right-hand side of a static-destination TX assignment, e.g. `setvar:tx.fruit=%{FRUIT}`. A static keyed selector such as `%{FRUIT:pear}` or `%{FRUIT.pear}` selects by key (ASCII-case-insensitive); no selected member becomes empty bytes. A bare selector accepts zero values as empty bytes or exactly one unkeyed value. More than one value, a keyed value in a bare scalar, or multiple matching keyed members returns a typed transaction error; assignment does not partially overwrite its destination on such an error. Provider failures remain errors. Request-aware/context-aware borrowed providers resolve synchronously at the assignment point, so earlier same-transaction extension context writes can be read. The assigned bytes are ordinary TX state and can be read by later rules/host APIs.

This does not support prefix/arithmetic interpolation, destination macros, nor registered-provider assignments in chain rules (load rejects these forms). These are Rust-provider semantics, not a native extension parity claim. See `tests/grouped_sources/registered_variable_logdata.rs`; run `cargo test --locked -p modsec --test extension_regressions registered_variable_logdata::`.

The grouped extension and typed-failure regression binary is `cargo test --locked -p modsec --test extension_regressions`; the `custom_extensions::`, `fallible_variable::`, `file_loader_configured_registration::`, `name_resolution::`, `registered_variable_logdata::`, and `typed_failures::` modules retain individual test filtering. For example, run `cargo test --locked -p modsec --test extension_regressions registered_variable_logdata::`.

## Variable target failure observations

`Observer::on_extension_failure` reports an actual failed registered variable
target or count-target call, with the transaction token, phase, actual rule or
chain-member ID, selector, category, and borrowed original `TransactionError`.
Inspect typed sources during the synchronous callback; copy only host-needed
metadata for later use. Existing errors and observer callbacks are unchanged,
and providers are never rerun. Success, unknown and empty results emit no failure
event. Callback panics are contained. Non-static transaction inputs remain valid.
This limited additive path does not cover assignment/logdata macro expansion,
operators or transformations; absence of an event does not imply success there.
