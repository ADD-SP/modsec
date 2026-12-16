# RULE-MSG-READBACK-001: missing TX in declared RULE:msg readback

- Category: semantic difference; status: fixed in Rust PR #831, independent verification pending.
- Scope: setvar RHS `%{RULE:msg}` when the current rule declares a message containing a missing TX reference. This is limited to readback expansion; it does not change RULE metadata declaration semantics or unrelated typed/unknown-variable failures.
- Found on: `0acdfbdfdde1b8d40b93e702baa5019db800317f` (upstream residual #820, comment 7759771969). Fix: `ab9403d92fbe29c100310429c71d58c6bd4851bb`.
- Original physical configuration: `fruit.conf`, consumed unchanged by both public-API clients. Native source: `native.cpp` uses installed, unmodified ModSecurity 3.0.17 C++ public API. Rust source: `crates/modsec/examples/t1445_measure.rs` uses `Engine`, `Ruleset`, and `Transaction` public API.

## Reproduction

From repository root, with v3.0.17 installed as `/usr/local` and reported by `pkg-config modsecurity`:

```sh
pkg-config --modversion modsecurity
c++ -std=c++17 verification/gaps/RULE-MSG-READBACK-001/native.cpp -o /tmp/rule-msg-readback-native $(pkg-config --cflags --libs modsecurity)
/tmp/rule-msg-readback-native verification/gaps/RULE-MSG-READBACK-001/fruit.conf
cargo run --locked -p modsec --example t1445_measure -- verification/gaps/RULE-MSG-READBACK-001/fruit.conf
cargo test --locked -p modsec --test setvar_destination_macro rule_message_readback
```

Input is local only: synthetic labels fruit, apple, pear; loopback transaction metadata. No traffic is sent.

## Actual results / coverage

The permanent Rust regression `rule_message_readback_projects_missing_tx_as_empty_without_losing_presence` asserts missing TX expands to empty inside declared message, suffix remains (`fruit-`), setvar stores it, and a later rule detects presence; a present empty message remains empty; absent declaration is distinguished from declared-empty behavior by existing message expansion path; nonempty and literal controls are included. Adjacent tests exercise logdata and later writes, ordinary embedded labels, no-match, fresh transaction, and errors for unsupported/unknown paths.

The Rust public API observation after the fix is recorded by running the command above. Paired native execution against the same physical config and full raw output are pending capture in the current environment; no parity claim is made until those outputs are present. Original minimum: declared `msg:'fruit-%{TX.absent}'`, then `setvar:TX.read=%{RULE:msg}`, followed by a check for `fruit-`; compare GET with missing reference and a literal/nonempty control. This discriminates treating a missing TX component as empty from suppressing the setvar or dropping declared metadata.

## Limits and follow-up

This is not a claim of complete ModSecurity compatibility. Scope is one readback expansion case and its controls. Independent §5.1 review/reproduction remains pending; broader RULE metadata behavior and unrelated parser/empty-literal cases are out of scope. Retain as permanent evidence and regression.

Observed same-config GET/POST results (unmodified native v3.0.17 vs Rust): both load; native GET emits rules 159601/159602 with `fruit-` and `read=fruit-`, POST emits 159603 with an empty message; Rust after fix yields the same values and `Ok(Continue)`. Native reports `load=ok` and processes all transactions. Rust before fix, built from parent `ab9403d^`, returns `Err(State(MissingVariable("absent")))` for GET and POST. `native.raw.txt`, `rust.raw.txt`, and `prechange-rust.raw.txt` preserve the original outputs. Native's additional control transactions are not part of the Rust example's fixed GET/POST loop; the permanent integration regression covers the literal/nonempty controls. Native stdout includes native logger callback notices and unique IDs; compare rule message values, not timestamp/ID text.

The empty-message `@exists` configuration was rejected by the current Rust engine as unsupported, so it was removed from the shared physical parity configuration rather than misrepresented as parity. Empty/present versus missing declaration remain covered by the Rust integration regression. This documents a scope limitation, not a behavior claim about native for that probe.

## T-1668 paired alias follow-up

The broader participant-side paired run is preserved under `../RULE-MSG-RETAINED-LOGDATA-001/evidence-t1668/` (source-only archive SHA-256 `a820a8c22808018366a5a184e025c85fe9f1ee83bf14daa6ade69446291c2871`). It includes both public client sources, 186 identical physical fixtures, raw native/BEFORE/AFTER stdout, stderr and exits, lockfiles, exact command/environment records, normalized observations, per-fixture comparisons, and assertions. BEFORE was the integrated #861 revision `f24ff26208b1861fdd9dc94274d4beec6be1b164`; AFTER was `591d5909618a96cf384e333e04d53cc9b1314410`. All 558 invocations completed with exit 0; source bytes were checked against each physical fixture. This is participating evidence, not independent verification.

The original public #854 examples were included: retained `RULE.msg` self-projection agrees already at BEFORE after #861; ordinary assignment `%{RULE.msg}` followed by TX readback differs at BEFORE (`InvalidMacro`) and agrees at AFTER (`copy=[feijoa]`). Literal, template, present-empty, missing and absent declaration controls plus SecAction/SecRule, miss and fresh PATCH/GET/PATCH controls were measured. Across 186 fixtures, normalized equality was 113/186 BEFORE and 133/186 AFTER; 21 changed, 20 improved and one moved from `InvalidMacro` to a more precise `MissingVariable`, with zero equal-to-unequal changes. Remaining measured differences are documented in the evidence report, including case-sensitive member distinctions and missing-TX behavior for `RULE.logdata`; no blanket casefold or fallback is justified. This report does not close independent verification or claim complete compatibility.
