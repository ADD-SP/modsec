# T1949-FUTURE-PHASE-LOG-001

- **Category/status:** confirmed retained-message behavior discrepancy; fixed in this PR, independent native recheck pending.
- **Origin:** public PR #949 comment 7780784199, tested there against the merged #949 head; this is a residual distinct from #949's phase-one correction and from #955's implicit-phase admission behavior.
- **Minimal synthetic input:**

  ```apache
  SecRuleEngine On
  SecRule REQUEST_HEADERS:X-Fruit "@streq Loquat" "id:995112,phase:2,pass,msg:'future quiet Loquat'"
  SecDefaultAction "phase:1,pass,log"
  SecDefaultAction "phase:2,pass,nolog"
  ```

- **Observed before fix:** Installed unmodified ModSecurity v3.0.17 retained no rule message through logging for synthetic Loquat transactions; Rust retained `995112 | future quiet Loquat` at request-body phase and later. Tamarillo did not match. Moving both defaults before the rule suppressed the retained message in both engines. Exact prior paired observation and scope are documented in public PR #949 comment 7780784199.
- **Fix:** Select the future default for the rule's effective log phase before falling back to the phase-one default. Explicit rule-level `log`/`nolog` remains authoritative. Non-log action inheritance and transformation selection are unchanged.
- **Regression:** `crates/modsec/tests/ordinary_log_phase_selection.rs` includes phase-default declaration permutations and explicit local flag controls; it executes header/body processing and inspects retained messages.
- **Limitations:** The public original comparison is preserved by reference, not regenerated as a new before/after native capture in this record. Independent reproduction against installed v3.0.17 remains required before closing. No security scenarios, intervention APIs, production FFI, or unsafe changes are involved.
