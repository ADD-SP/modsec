# Engine guide

This guide describes the current synchronous Rust API; it does not claim complete ModSecurity compatibility.

## Compile and process phases

`Engine::compile_source(source_id, bytes)` parses and compiles in-memory SecLang. Use `Engine::compile_file(path)` to load a file and its local includes, or parse explicitly and call `Engine::compile_with(&ast, registry)`. All return `Result<Engine, EngineError>`. The compiled engine and registry snapshot are immutable and can be shared.

An engine transaction borrows its input for the transaction's lifetime. Construct `TransactionInput` from borrowed byte slices or owned `Cow` data, call `engine.transaction(&input)`, then synchronously call `process_phase(Phase::...)`. Phases are Connection, Uri, RequestHeaders, RequestBody, ResponseHeaders, ResponseBody, and Logging; process the phases appropriate to the host's lifecycle. Inspect `state()` and `intervention()` after processing. Errors are returned, not printed.

## Reload and concurrency

Build a replacement Engine off the request path, then publish it using the host's chosen synchronization mechanism (for example, an `Arc` behind an `RwLock`). A transaction holds a borrow of its original engine, so existing transactions finish on the old rules while later transactions can use the replacement. Engine is immutable; transactions have independent state. `borrowed.rs` demonstrates moving a transaction with scoped borrowed request bytes to a worker thread without extending their lifetime.

## Extensions

The `RegistryBuilder` registers `OperatorFactory`, `TransformationFactory`, `ActionFactory`, `VariableFactory`, and `Observer`. Implementations are synchronous. Factories compile payloads; runtime callbacks receive scoped capability contexts and byte slices. Operator and transformation names are used by rules; actions and variables are likewise referenced by name. Observer registration establishes per-transaction observers for emitted execution events. See runnable `examples/extension.rs` for all five contracts. Registration does not imply that every SecLang construct or engine feature is implemented.

## Current scope and limitations

This API and implementation are evolving. Supported directives, operators, transformations, actions, variables, collections, configuration, and transaction behavior are limited to what the current implementation actually implements. Consult crate documentation and tests before relying on a feature. No claim of full v3.0.17 or CRS compatibility is made here. Plugins are statically registered Rust values; dynamic loading and asynchronous callbacks are not provided.

## Build examples

From the workspace root: `cargo run -p modsec --example borrowed` and `cargo run -p modsec --example extension`.
