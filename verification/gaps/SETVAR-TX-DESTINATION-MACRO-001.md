# SETVAR-TX-DESTINATION-MACRO-001: computed ordinary TX destination

- **Category:** semantic difference / compatibility feature
- **Status:** partial; measured native parity has confirmed computed assignment behavior, with known load/error mismatches documented below.
- **Discovered on:** `4a1ce15d138e4a6105be847f7b62d4b618718a69`.
- **Scope:** ordinary transaction-local `setvar:TX.<destination>=<value>` where destination contains a TX macro. No chains, other namespaces, recursive expansion, persistence, or custom behavior is claimed.

## Probe and current evidence

Synthetic rule words only. Rust public `Engine::load`, transaction creation, phase execution and `tx_get` are exercised in `crates/modsec/tests/setvar_destination_macro.rs`:

- populate `TX.kind=fruit`, assign `TX.%{TX.kind}_apple=ripe`, and verify the later selector `TX:fruit_apple` denies and reads back `ripe`;
- run twice with the same immutable ruleset and verify each fresh transaction's result;
- preserve literal destination behavior;
- changing `TX.kind` from `fruit` to `pear` before a second computed assignment writes `TX:pear_apple=plum` while preserving `TX:fruit_apple=ripe`; each of two fresh transactions independently repeats the writes;
- literal `!TX.apple` deletes the key. Rust's literal, unknown-macro and computed-unset observations are also covered.

Reproduce: `cargo test -p modsec --locked --test setvar_destination_macro`.

## Outstanding matrix

Native v3.0.17 public API observations (Designer agent-1954; synthetic `apple`, `pear`, `peach`, `plum` values): `setvar:'tx.%{tx.label}=peach'` after setting label `apple` writes `TX:apple=peach`; changing label to `pear` and assigning `plum` writes `TX:pear=plum`, leaving apple unchanged. Later literal selectors read the values. Repeating the rules in two transactions confirms reset/isolation. Literal `!tx.apple` loads and removes the value. Computed unset (`!tx.%{tx.label}`), with or without `=`, rejects at load; unknown `%{FRUIT:pear}` rejects at load; missing `%{tx.label}` is accepted and produces no apple/pear readback.

Rust agrees on concrete computed assignment, repeated destination change, later readback, reset, and literal deletion. **Known mismatches:** Rust accepts an unknown TX destination macro at load and fails at execution with missing-variable error (native rejects at load); Rust accepts computed unset at load (native rejects); Rust fails on a missing TX macro at execution (native accepts and writes no destination). These remain unresolved compatibility gaps; no claim of full parity. Reproduce Rust: `cargo test -p modsec --locked --test setvar_destination_macro`. Native unset/unknown load behavior was measured; matching Rust load-path behavior remains future work. Earlier failed C++ build omitted `modsecurity::` namespaces and is not evidence.
