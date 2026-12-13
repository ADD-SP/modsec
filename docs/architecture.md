# Architecture (bootstrap)

This repository is a Rust workspace for an independent, native rule engine targeting observable compatibility with ModSecurity v3.0.17. The design contract is recorded in the T-003 architecture artifact. This bootstrap is infrastructure only: it does **not** implement or claim compatibility for any rule syntax or engine behavior.

## Workspace boundaries

- `crates/modsec-syntax` is the initial standalone syntax library. It is deliberately empty apart from crate documentation. Future lexer, parser, and AST work belongs here.
- `verification/` and `tools/` are excluded from Cargo workspace membership. Any verification utilities placed there are separate projects and must not become production dependencies.
- Production code is expected to remain safe Rust; the workspace currently forbids unsafe code and introduces no dependencies.

Further crates for core types, compilation, runtime, public facade, and native adapters are design targets, not present implementations. Their eventual dependency direction and responsibilities must follow the T-003 artifact. Synchronous APIs, byte-oriented inputs, immutable compiled rulesets, and transaction ownership are design constraints, not APIs delivered by this bootstrap.

## Compatibility and validation status

No lexer, parser, compiler, runtime, verifier, or reference adapter exists in this bootstrap. No ModSecurity or CRS compatibility testing has been performed. Verification-tool isolation and deferred validation must be tracked by the owning task/PR; exclusion from the workspace does not itself establish tool correctness.
