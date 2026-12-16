# Rust extensions

The Rust extension API is configured on `EngineConfig` and is synchronous. A registered scalar `Variable` can be referenced in a direct rule's ordinary retained `msg` and `logdata` as `%{NAME}`, even when it is not a rule target. The compiled rule retains the registered provider binding; each matching transaction resolves it against that transaction's request and public `ExtensionContext`. Provider errors are returned as typed transaction errors and retain their source. Missing values expand to empty text; a present empty scalar also contributes empty text.

This increment supports a bare registered scalar name and at most one unkeyed value in retained message text. Multiple values and keyed values are rejected, not silently projected. Chained rules and response/assignment consumers are outside this route; registered variables used in unsupported consumers are not implicitly made available there. Existing native macros, targeted registered-variable consumption and `MATCHED_VAR` keep their existing resolution behavior. Register names through the existing variable registry; do not use this feature as a substitute for engine transaction state.

See `examples/registered_variable_logdata.rs` and `tests/registered_variable_logdata.rs` for a complete local example and regression test. No native extension API equivalent is provided.
