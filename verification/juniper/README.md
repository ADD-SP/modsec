# Juniper grammar-based case generator

Juniper emits the v1 batch transport, one compact JSON case per line. It is a standalone tool and does not depend on or link to the engine. Rules use ModSecurity SecLang directives and synthetic, local-only transactions.

```sh
cargo run --release -- --seed 17 --count 100 --mode mixed --offset 0
```

Modes: `grammar`, `combination`, `mutation`, `mixed`, and `foundation`. `--seed` and `--count` are required; offset defaults to zero. The global case index controls selection, so adjacent shards with one seed reproduce the unsharded stream. Mutation mode includes syntax rejection fixtures (`transactions: []`); executable cases pair rules with a synthetic request. Foundation is a focused subset: method/URI/ARGS/header conditions, basic transformations, TX updates/readback, pass/log and deny/status actions. It is intended for early acceptance/rejection and effect checks, not broad compatibility claims.

Coverage dimensions include request variables, response status, scalar and collection operators, transformation selection, disruptive and non-disruptive actions, TX arithmetic/readback, syntactic rejection, and request header/body/URI inputs. Randomness changes meaningful rule selections and inputs, not cosmetic identifiers alone. IDs are opaque and not unique-case evidence.

The current implementation is an initial compact generator, not a substitute for a complete official grammar implementation. The official source reference is `/opt/modsecurity-3.0.17`; notably SecLang target syntax, action argument escaping, chaining, macro expansion, phase interactions, and configuration directives are not comprehensively modeled yet. The generated corpus requires execution against both engines before counting as differential validation.

## Development

`cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo +nightly fmt --all -- --check`. No third-party crates are currently used, therefore there are no direct or transitive crate versions to age-check. Cargo.lock records the dependency-free workspace.
