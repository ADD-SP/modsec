# Native synchronous engine contract

Status: proposed implementation contract, not an implemented API or compatibility claim.
Reference: unmodified ModSecurity v3.0.17; first integration target: CRS v4.31.0.
The Chinese companion is `architecture.zh-CN.md`.

## Ownership, lifecycle and API

All load, compile and execution calls are synchronous. The core neither requires nor
starts an async runtime. Integrations schedule blocking work themselves.

Proposed signatures (notation, not executable examples):

```text
EngineBuilder::build(self) -> Result<Engine, ConfigurationError>
Engine::compile(&self, sources: &mut dyn SourceResolver) -> Result<Arc<RuleSet>, LoadError>
Engine::transaction<'input>(&self, rules: Arc<RuleSet>, metadata: Metadata)
    -> Result<Transaction<'input>, TransactionError>
Transaction::request_headers(&mut self, input: Headers<'input>) -> Result<StageOutcome, TransactionError>
Transaction::request_body(&mut self, input: Body<'input>) -> Result<StageOutcome, TransactionError>
Transaction::response_headers(&mut self, input: Headers<'input>) -> Result<StageOutcome, TransactionError>
Transaction::response_body(&mut self, input: Body<'input>) -> Result<StageOutcome, TransactionError>
Transaction::finish(&mut self) -> Result<StageOutcome, TransactionError>
```

Include a connection/URI input step before request headers. `Metadata`, header names,
values, URI and bodies are bytes, not assumed UTF-8. Input wrappers contain
`Cow<'input, [u8]>` (and vectors of those for headers/chunks). Borrowed inputs remain
readable in later phases; owned variants support immediately reusable host buffers.
All borrowed inputs must outlive the transaction, not merely the call. Copy only
when mutation or retention beyond the borrow requires it. Streaming chunks may be
retained as separate borrows; flatten only for consumers requiring contiguous bytes.
A scoped thread can move a transaction containing non-static borrows; an unscoped
thread requires appropriately long-lived/owned inputs. No lifetime erasure.

`Engine: Send + Sync`, `RuleSet: Send + Sync`; `Transaction<'input>: Send`, not
promised `Sync`. Enforce with compile-time positive assertions and compile-fail
borrow tests. No handwritten unsafe trait implementations merely to meet bounds.
Engine holds an immutable registry and shared services. Each transaction owns an
Arc snapshot of the engine services and rules, so dropping Engine is safe. Reject
rules compiled for an incompatible registry identity at transaction construction.
Rules are immutable after compilation. Reload produces another Arc, never mutates
existing transactions. Host publishes the chosen Arc for new requests.

The runtime state machine returns typed invalid-transition errors; it must model
reference-supported early termination, repeated input and logging behavior rather
than assuming each HTTP message is well-formed. `StageOutcome` separates continue,
intervention and completion. Interventions include status, redirect and parameters;
errors are separate. Define repeated-call behavior through oracle fixtures before
freezing the API. Persisted state uses explicit services with per-key atomicity and
clock/expiry contracts; never a global execution lock. Transaction-local scratch,
captures, control overrides and collections are not shared across requests.

## Workspace and module boundaries

| Component | Owns / contract | Dependencies |
| --- | --- | --- |
| `modsec-types` | byte spans, source IDs, typed diagnostics, immutable common values | standard library initially |
| `modsec-seclang` | generated lexer and parser, source map, syntax tree; no execution | types, selected generators |
| `modsec-engine` | public facade, registry, compiler, immutable IR, synchronous runtime | types, seclang, narrow backend wrappers |
| backend wrapper crates as needed | PCRE2/XML/injection resource ownership and checked FFI | native libraries only as justified |
| `tools/*` workspace members | oracle adapters, differential tools, generators, benchmarks | may depend on engine; never reverse |

Keep compiler and runtime separately testable modules initially, avoiding a premature
crate per feature. Lexer/parser/AST have no Send/Sync promise. Frontend returns
byte-spanned syntax and diagnostics, not executable callbacks. Compiler resolves
names, phase plans, rule chains, defaults, removals and includes in source order;
returns an immutable rule set only on successful load. Do not imply rollback of
external include resolution or host service side effects: specify and test those
separately against reference behavior. Resolver owns include policy, path identity,
ordered expansion, cycle/resource errors and source content ownership. Preserve
original source maps through continuation/unescaping; do not globally normalize
bytes before lexical analysis. IR is private and is not a compatibility surface.
Runtime consumes only compiled plans and services; it does not reparse rules.

## Extension contract

Register named factories on EngineBuilder before build; registry then freezes.
Factories validate/compile parameters during rule compilation. Shared factories and
compiled extension instances require Send + Sync because rules are shared; any
transaction-local extension state requires Send only. Do not impose these bounds
on frontend scratch or callbacks which never cross threads. Duplicate names and
built-in override policy produce typed configuration errors, not implicit overrides.

| Public trait family | Input / output | Mutation boundary |
| --- | --- | --- |
| Operator | byte input + read-only evaluation context -> match, owned captures or typed error | no arbitrary transaction mutation |
| Transformation | byte input -> borrowed unchanged bytes or owned transformed bytes | output borrow tied to input, not temporary scratch |
| Action | explicit action context -> effect/error | controlled transaction mutations and ordered effects |
| Variable | selector + read-only context -> ordered named byte values/error | use owned results initially; optimize borrowing later |
| Observer | synchronous ordered event + read-only snapshot | no mutable transaction access; no retained event borrows |

Use object-safe traits for registered extensions and concrete internal built-ins
where useful. No async trait methods. No callbacks under persistence locks.
Observers distinguish rule evaluation, match, captures, variable/effect changes,
intervention and finalization; include transaction/rule/phase identity and sequence.
Events are instrumentation, not a requirement to copy reference internal ordering.
Observable action and log ordering remains compatibility-critical. Diagnostic
observers must not become the sole source of compatibility observations.
Extensions return typed errors; do not print or silently convert errors to no-match.
Document panic policy: host extension panic propagates in Rust, no blanket unwind
recovery promise; native callbacks must prevent unwinding across FFI boundaries.

Errors implement Error and Display with source chains, categories and optional
source ID/byte range/line/column. Separate configuration, lexical, syntactic,
compilation, resource, extension and stage errors; callers never parse messages.
Logs are returned through configured sinks/events, not stdout/stderr.

## Milestones and acceptance gates

1. Frontend spike: generated byte lexer/parser, spans, continuation/quote/macro
   fixtures, malformed-input tests and dependency audit. No handwritten frontend
   fallback without concrete generator failure evidence.
2. Vertical slice: safe synchronous API, one complete rule through all phases,
   five extension families, retained borrowed inputs, scoped-thread move and reload
   tests. No claim that a small operator subset is CRS-compatible.
3. CRS integration: all CRS v4.31.0 rules/configuration and official tests; compare
   actual loading, phases, captures, state, actions, intervention and logs.
4. Full compatibility: remaining v3.0.17 features, official suites and persistent
   cross-transaction behavior, archived minimized counterexamples.
5. Acceptance then performance: independent final verification, coverage gates and
   100 million fresh deduplicated effective cases; optimize only after compatibility.

Each milestone needs independent review and SHA-bound evidence. Design-only changes
need document/example checks. Actual API/cross-module implementation changes require
full random verification (one million effective cases), not a documentation waiver.
Unsafe/FFI affected-object inventories require independent per-object safety reports;
no unsafe exists in this design change. Bootstrap deferrals must be registered,
never reported passed. Two isolated generator authors and two independent critical
differential tools remain Driver responsibilities; this design is not a shared
verification algorithm. Do not transmit isolated authors' materials through this team.

Implementation PRs must check every new locked transitive/build/dev crate release
is older than 336 hours, record source timestamps and run audit/deny. Use Edition
2024, stable production, nightly fmt, warnings-denied builds/Clippy and llvm-cov.
Native wrappers document versions, threading and lifecycle, and receive dedicated
unsafe verification. No production linkage to libmodsecurity. Reference execution
uses isolated local synthetic inputs, never external traffic or preemptive instrumentation.
