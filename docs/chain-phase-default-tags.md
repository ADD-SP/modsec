# Inherited default tags on rule chains

The compiler applies a phase's final `SecDefaultAction` tags to each physical
rule member before composing a successful chain message. Because chain tags are
retained leaf-to-starter, inherited tag occurrences repeat once per member and
retain their order and duplicates. Standalone rules continue to receive the
phase default once. A chain that does not complete retains no chain message.

The scoped reproduction and exact shared input are in
`verification/native/chain-phase-default-tags/`. Run
`verification/native/chain-phase-default-tags/reproduce.sh` to compile a client
against the installed public ModSecurity v3.0.17 API and observe two fresh local
transactions. Run
`cargo run --locked -p modsec --example chain_phase_default_tags -- verification/native/chain-phase-default-tags/chain-min.conf`
for the Rust public API. The file hash, commands, raw pre-fix Rust output, raw
fixed Rust output, and native output are retained in the gap record
`CHAIN-PHASE-DEFAULT-TAGS-001`.

This is one two-member phase-2 synthetic fruit-label case. It is not a complete
compatibility claim. Multiple defaults, local duplicate labels, declaration
placement, ordinary non-chain and no-default controls, incomplete chains, and
further chain shapes require their recorded regression/independent observations;
no claim is made for unmeasured native behavior. The adjacent
`CHAIN-MESSAGE-METADATA-001` covers its separately measured no-default behavior.
No normalization is applied to ordered tags. The Rust-only API result is not a
native API shape equivalence claim.

A participating designer's source-only base characterization (not independent
verification) is retained under
`verification/native/chain-phase-default-tags/characterization/`. It contains
17 same-file fixtures and clients, raw outputs and commands. It measured two and
three members, repeated/multiple default and local labels, phase-1/2 placement,
standalone/no-default controls, successful matching, member misses, incomplete
runtime prefixes and fresh transactions. The full original `early.conf` and
`late.conf` were unavailable; similarly named placement variants are newly
constructed and are not represented as originals. See the report for exact
scope, outcomes and native/API observation limits. Independent verification on
the fixed main remains pending.
