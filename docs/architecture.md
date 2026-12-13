# Architecture (bootstrap)

This repository is a Rust workspace for an independent, native rule engine targeting observable compatibility with ModSecurity v3.0.17. The design contract is recorded in the T-003 architecture artifact. This bootstrap is infrastructure only: it does **not** implement or claim compatibility for any rule syntax or engine behavior.

## Workspace boundaries

- `crates/modsec-syntax` is the initial standalone syntax library. It is deliberately empty apart from crate documentation. Future lexer, parser, and AST work belongs here.
- `crates/modsec-core` provides a small safe-Rust transaction input/lifecycle primitive. Request bytes may be borrowed or owned and phases advance synchronously. It is not a ruleset executor, does not model response inputs or intervention, and does not claim protocol or ModSecurity behavior.
- `verification/` and `tools/` are excluded from Cargo workspace membership. Any verification utilities placed there are separate projects and must not become production dependencies.
- Production code is expected to remain safe Rust; the workspace currently forbids unsafe code and introduces no dependencies.

Further crates for compilation, runtime, public facade, and native adapters are design targets, not present implementations. Their eventual dependency direction and responsibilities must follow the T-003 artifact. Immutable compiled rulesets, rule execution, response inputs and transaction execution state remain unimplemented.

## Compatibility and validation status

No lexer, parser, compiler, rules runtime, verifier, or reference adapter exists in this bootstrap. The lifecycle primitive has unit tests only; no ModSecurity or CRS compatibility testing has been performed. Verification-tool isolation and deferred validation must be tracked by the owning task/PR; exclusion from the workspace does not itself establish tool correctness.
