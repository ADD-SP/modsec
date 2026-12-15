# SETVAR-TX-DESTINATION-MACRO-001: computed ordinary TX destination

- **Category:** semantic difference / compatibility feature
- **Status:** implemented in PR #469; public v3.0.17 comparison and independent confirmation pending.
- **Discovered on:** `4a1ce15d138e4a6105be847f7b62d4b618718a69`.
- **Scope:** ordinary transaction-local `setvar:TX.<destination>=<value>` where destination contains a TX macro. No chains, other namespaces, recursive expansion, persistence, or custom behavior is claimed.

## Probe and current evidence

Synthetic rule words only. Rust public `Engine::load`, transaction creation, phase execution and `tx_get` are exercised in `crates/modsec/tests/setvar_destination_macro.rs`:

- populate `TX.kind=fruit`, assign `TX.%{TX.kind}_apple=ripe`, and verify the later selector `TX:fruit_apple` denies and reads back `ripe`;
- run twice with the same immutable ruleset and verify each fresh transaction's result;
- preserve literal destination behavior;
- an unknown TX macro destination produces an execution error (`State(MissingVariable("absent"))`), rather than silently creating a key.

Reproduce: `cargo test -p modsec --locked --test setvar_destination_macro`.

## Outstanding matrix

No public v3.0.17 result is recorded yet; this item remains open. Required reference runs should separately cover populate, computed assignment, later selector readback, changing the label then repeating the assignment, unset, transaction reset, and literal/unknown controls. Preserve load acceptance and exact public transaction effects/errors. The first attempted local C++ probe failed to compile because it omitted `modsecurity::` namespaces; it provides no behavior evidence and must not be treated as a result.
