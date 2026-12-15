# SETVAR-TX-DESTINATION-MACRO-001: computed ordinary TX destination

- **Category:** semantic difference / compatibility feature
- **Status:** partial; the delivered behavior is limited to ordinary computed TX assignments whose referenced TX selector exists. Other destination forms below are explicitly excluded from the compatibility claim and remain open gaps.
- **Discovered on:** `4a1ce15d138e4a6105be847f7b62d4b618718a69`.
- **Scope:** ordinary transaction-local `setvar:TX.<destination>=<value>` where destination contains a TX macro that resolves at execution. Unknown namespaces, missing selectors, computed unset, chains, other namespaces, recursive expansion, persistence, or custom behavior are not covered by the delivered compatibility claim.

## Probe and current evidence

Synthetic rule words only. Rust public `Engine::load`, transaction creation, phase execution and `tx_get` are exercised in `crates/modsec/tests/setvar_destination_macro.rs`:

- populate `TX.kind=fruit`, assign `TX.%{TX.kind}_apple=ripe`, and verify the later selector `TX:fruit_apple` denies and reads back `ripe`;
- run twice with the same immutable ruleset and verify each fresh transaction's result;
- preserve literal destination behavior;
- changing `TX.kind` from `fruit` to `pear` before a second computed assignment writes `TX:pear_apple=plum` while preserving `TX:fruit_apple=ripe`; each of two fresh transactions independently repeats the writes;
- literal `!TX.apple` deletes the key. Rust's literal, unknown-macro and computed-unset observations are also covered.
- public `tx_get` readback observes literal assignment bytes, both computed destinations after the label changes, and `None` after deletion; a separate fresh transaction also begins without the deleted key. A later literal `TX:apple` selector following deletion does not deny. These are ordinary transaction-local observations, not native value-getter equivalence.

Reproduce: `cargo test -p modsec --locked --test setvar_destination_macro`.

## Outstanding matrix

Native v3.0.17 public API observations (Designer agent-1954; synthetic `apple`, `pear`, `peach`, `plum` values): `setvar:'tx.%{tx.label}=peach'` after setting label `apple` writes `TX:apple=peach`; changing label to `pear` and assigning `plum` writes `TX:pear=plum`, leaving apple unchanged. Later literal selectors read the values. Repeating the rules in two transactions confirms reset/isolation. Literal `!tx.apple` loads and removes the value. Computed unset (`!tx.%{tx.label}`), with or without `=`, rejects at load; unknown `%{FRUIT:pear}` rejects at load; missing `%{tx.label}` is accepted and writes an empty TX key, observed through whole-TX `MATCHED_VAR_NAME=TX:` and value `peach`.

Rust agrees on concrete computed assignment, repeated destination change, later readback, reset, and literal deletion. Rust's public regression explicitly asserts acceptance at load for both `TX.%{FRUIT:pear}=peach` and `!TX.%{TX.kind}`. **Known mismatches:** native `unknown.conf` rejects the unknown namespace macro at load with `Expecting a variable`; Rust accepts it. Native rejects computed unset `!tx.%{tx.label}` at load with `Expecting an action` (and the form with `=` with `unexpected SETVAR_OPERATION_EQUALS`); Rust accepts the no-equals form. Rust fails on a missing TX macro at execution whereas native accepts and writes the empty TX key. These remain unresolved compatibility gaps; no claim of full parity. The exact native load outcomes and configs are retained in public evidence artifact `60cbe95e-e66d-40bf-975b-2d6280841092` (`outcomes.txt`, `unknown.conf`, `unset-no-equals.conf`, `lifecycle.conf`); reproduce using the artifact's `reproduce.sh` as described above. Reproduce Rust: `cargo test -p modsec --locked --test setvar_destination_macro`. Native public evidence artifact `60cbe95e-e66d-40bf-975b-2d6280841092` (`T826-native-fruit-evidence.tar.gz`, SHA-256 `ffaa54c8f2a7945ad8b1e7181b842bb580fb6d148e1b52634319b343cfe1cabf`) retains executable C++ client, fixtures, exact command/environment and raw output; extract in `/tmp` and run `bash /tmp/fruit-evidence/reproduce.sh`. It uses unchanged local v3.0.17, official source hash verified, without instrumentation/network. Earlier failed C++ build omitted `modsecurity::` namespaces and is not evidence.

Independent native rerun (agent-1936, current assignment): extracted the retained fixture archive in a clean scratch container, verified `pkg-config` reports ModSecurity `3.0.17`, and ran its `reproduce.sh` followed by `cat outcomes.txt`. It reconfirmed the changed-label assignments and literal deletion/reset observations above; unsupported unknown-namespace and computed-unset forms reject at load, while missing-selector and no-equals computed-unset controls match the distinctions above. Run summary: artifact `5f0da098-92e4-4156-b140-9bf3cc6dbca5`; source archive SHA-256 `ffaa54c8f2a7945ad8b1e7181b842bb580fb6d148e1b52634319b343cfe1cabf`. No instrumentation, network, or non-synthetic inputs were used. This is corroboration of the existing matrix, not a new compatibility claim.
