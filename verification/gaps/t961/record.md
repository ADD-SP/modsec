# T-961 / #526: relative arithmetic on stored string values

Status: implementation-side fix and author-produced native reproduction; independent review/reverification remains required.

Discovery SHA: `96e1943729da069d3a9b17a425fcf9bae3b518ff`. Public evidence: #526 comments 7740141499 and 7740231807. Complete original/transcribed fixtures, reduced controls, exact native client, raw paired outcomes, checksums, environment and source provenance are retained here. `README.md` and `README.zh-CN.md` provide reproduction and limitations.

Observed upstream v3.0.17 behavior: `TX.fruit=12pear`, then `TX.fruit=+2`, is `14` for a later exact-match; expected `15` does not match. Plus/minus, numeric, nonnumeric, numeric-prefix operand and expanded macro controls are retained. Moving exact-match to phase1 or prepending repeated unconditional values does not change the reduced result. This shows neither phase transition nor prior repeated assignments are necessary in the reduced case; outputs do not expose conversion internals.

Rust behavior is implemented/tested by decimal-prefix parsing of stored and expanded operand values independently. See `crates/modsec/tests/relative_tx_stored_prefix.rs` and `state.rs::apply_setvar_bytes_with_rule_revision`. No member-name grammar, API or error-contract change intended. Native fixture client loads each full rules file via public `RulesSet::load`, then runs five fresh public transactions and records return values/intervention/rule messages; this is not an adapter artifact. Native evidence is designer-produced, not independent verification. Rust public-engine regression is separate.

Limits: exact-match outcomes indirectly observe strings, not internal conversion order; finite ordinary inputs only. No extremes, broad compatibility claim, or independent acceptance conclusion.
