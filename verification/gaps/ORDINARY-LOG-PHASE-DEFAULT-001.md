# Ordinary rule log selection by effective phase

**Category:** semantic difference; **status:** implementation and author-side replay complete; independent confirmation pending. **Found on:** `11776d843b531f5ce2b1cd98f222d88dd33bbe3e` (#916 public comment 6375501422). **Scope:** retained ordinary `SecRule` labels selected by a phase-scoped `SecDefaultAction`; not phase admission or transform selection.

## Recorded behavior rows

| Behavior | Native v3.0.17 measurement | Rust before | Rust after |
|---|---|---|---|
| Earlier default then phase-1 rule | Earlier phase-1 `nolog` controls implicit and explicit phase-1 ordinary rule labels; explicit `log` overrides | Used latest declared phase default, so a later phase-2 default could override | Phase-1 selection; explicit `log` remains effective |
| Neighbor phase defaults | phase-1 `nolog`, phase-2 `log`: phase-1 implicit and explicit labels suppressed; phase-2 explicit label retained; setvar effects execute regardless | Latest phase default could incorrectly select phase 2 for implicit rules | Select phase 1 for implicit rules and explicit phase for phased rules |
| Reverse neighbor defaults | phase-2 `nolog`, phase-1 `log`: implicit and phase-1 labels retained; phase-2 label suppressed, while its setvar effect executes | Selection happened to vary by latest setting rather than each rule's effective phase | Per-rule effective phase selection |

Rows above are paired native/Rust source/result observations. Native measurement is author-provided. I independently replayed all 40 exact physical configuration files from artifact `6f4b69d5-0bfe-4967-8aba-b762ee325724` (archive SHA256 `0664c41f50c2cc29ee7ee6828757819731b43027a30bc2ae0cbb481a277ea960`) through the Rust loader and request-header/body phase API; all loaded and executed successfully. The focused Rust regression asserts phase-one retained labels, explicit override and phase-two suppression. The replay confirms paired native rows at the control profiles. See preserved full inputs, fixture hashes, `inputs.tsv`, `summary.tsv`, `raw.tsv`, `normalized.json`, and `REPORT.md` in the artifact. Reconstructed files are not claimed byte-identical to the inaccessible historical archive. Lowercase and mixed-case variants and before/after declaration order were included. Explicit log/nolog flags were retained as overrides.

Permanent focused regression: `crates/modsec/tests/ordinary_log_phase_selection.rs`; prior explicit flag regressions remain in `log_flag_case.rs` and `rule_messages.rs`. Exact native replay is constrained to the 40 synthetic fixtures and described observations; no general compatibility claim. The independent §5.1 confirmation is pending. Out of scope: SecAction/log selection, action updates, non-log default inheritance, phase admission (T-1876), transformation phase scopes (T-1882), chain edge combinations beyond provided controls, and audit sink behavior. No project-authored unsafe/FFI objects are changed or affected.
