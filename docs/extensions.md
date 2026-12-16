# Rust extensions

The Rust extension API is configured on `EngineConfig` and is synchronous. A registered scalar `Variable` can be referenced in a direct rule's ordinary retained `msg` and `logdata` as `%{NAME}`, even when it is not a rule target. The compiled rule retains the registered provider binding; each matching transaction resolves it against that transaction's request and public `ExtensionContext`. Provider errors are returned as typed transaction errors and retain their source. Missing values expand to empty text; a present empty scalar also contributes empty text.

This increment supports a bare registered scalar name and at most one unkeyed value in retained message text. Multiple values and keyed values are rejected, not silently projected. Chained rules and response/assignment consumers are outside this route; registered variables used in unsupported consumers are not implicitly made available there. Existing native macros, targeted registered-variable consumption and `MATCHED_VAR` keep their existing resolution behavior. Register names through the existing variable registry; do not use this feature as a substitute for engine transaction state.

See `examples/registered_variable_logdata.rs` and `tests/registered_variable_logdata.rs` for a complete local example and regression test. No native extension API equivalent is provided.

### Registered scalar in ordinary messages (bounded increment)

A matched, non-chain rule's ordinary `msg` template can expand a registered bare scalar such as `FRUIT`; the value is resolved only after the rule matches. The provider must return zero or one unkeyed value. Absence expands to empty text, an explicitly empty value remains a successful empty value, and multiple or keyed values produce a typed transaction error. Provider errors remain typed errors. Message callbacks using byte metadata observe the same retained bytes as the saved message; invalid UTF-8 is not normalized. Updated message templates follow the same rule. This does not add registered-provider expansion to TX assignment values, chain continuation, or keyed selectors. Native built-in macros remain supported independently; the Rust provider is not a native extension claim.

The regression suite has a native literal control using `TX.fruit` and a Rust-only provider case on equivalent physical rule text. The former does not exercise registered providers. Assignment expansion and later TX readback are follow-up scope.

The grouped public-consumer regression binary is `cargo test --locked -p modsec --test custom_extensions`; its `combined::` and `transformations::` modules retain individual test filtering.
