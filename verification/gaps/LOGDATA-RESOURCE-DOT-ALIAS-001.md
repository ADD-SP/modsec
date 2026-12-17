# LOGDATA-RESOURCE-DOT-ALIAS-001 — retained logdata RESOURCE dot alias

- **Category/status:** compatibility gap; partially implemented, independent paired verification pending.
- **Scope:** retained `logdata` expansion recognizes qualified `%{RESOURCE.member}` in addition to `%{RESOURCE:member}`. Only this family/delimiter is added; member validation, empty expansion when unavailable, and normal later evaluation remain unchanged. Dotted member names are not split or accepted by the existing literal-member grammar.
- **Discovery SHA:** `a03736baf8572108138f6b3c9c77edfce0a4b2e5`.
- **Native evidence:** public report #1007 review 6383360210 records that unmodified v3.0.17 executed the dot-form example, while Rust on that revision returned `InvalidMacro("RESOURCE.label")`. That report's clients/fixture were reconstructed for the #1007 study, not the original reporter's client or input. It explicitly identifies dot-form support as an existing follow-up; it did not test this patch.
- **Rust regression:** `crates/modsec/tests/resource_binding_action.rs::retained_logdata_expands_qualified_resource_dot_alias_only`; verifies mixed-case dot-form alias alongside colon control, absent member, and subsequent ordinary RESOURCE selector after assignment.
- **Verification limitation:** targeted Rust suite only; no native side-by-side run for this patch and no claim of gap closure. Unavailable/unbound, empty assigned values and malformed/unknown family paired outcomes remain unverified.
- **Repair:** narrow qualified prefix alias in retained-logdata expansion; no collection lifecycle, binding, TX ordering or fallback changes intended.
