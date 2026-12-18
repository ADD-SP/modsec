# T2958-UNKNOWN-ASSIGNMENT-MACRO-001

- Category: semantic difference; status: implementation / independent native replay pending.
- Scope: load-time admission of assignment RHS macro references; distinct from retained IP/RESOURCE value re-expansion and literal-percent execution.
- Fixed-source observation: `8dc3adb58cf80f21294495814787e83016c6e4a9`.
- Original case: evidence artifact `a4a73a40-4fd9-4653-b0ff-61f6418077c6`, ordinal 2 (`verifier-fresh-2`); full original rules, input, runner, and raw paired outputs: artifact `5d926295-e131-4ebb-8a55-d4505fc2248e`.
- Original rule: `SecRule REQUEST_METHOD "@streq POST" "id:294202,phase:1,pass,nolog,setvar:RESOURCE.payload=%{MISSING_TOKEN}"` (with resource binding in preceding action).
- Native v3.0.17: rejects load (return -1, line 4, diagnostic `Expecting a variable, got: : MISSING_TOKEN}`). Rust at fixed SHA: accepted load; request_headers ends with typed `TransactionError::State(InvalidMacro("MISSING_TOKEN"))` and skips later phases.
- Root: assignment RHS compiler admission validated qualified selectors but left unknown bare names to runtime expansion. Change scopes additional validation to unknown bare names while retaining registered and supported variable names and typed runtime failures for known-but-unavailable values.
- Reduced regression: `SecAction "id:295800,phase:1,pass,nolog,initcol:resource=orchard"` followed by `SecAction "id:295801,phase:1,pass,nolog,setvar:RESOURCE.payload=%{MISSING_TOKEN}"`; expected load rejection at line 3. Permanent test: `ordinary_setvar::setvar_assignment_values::unknown_bare_assignment_macro_is_rejected_at_load_but_known_runtime_errors_stay_typed`.
- Reproduction: `cargo test -p modsec --test ordinary_macro_setvars unknown_bare_assignment_macro_is_rejected_at_load --locked`.
- Native reproduction: pending. Need independently replay reduced case and old observer expectations against unmodified `/usr/local` ModSecurity v3.0.17 before confirming old expectation corrections.
- Related existing gap `REG-IP-LOGDATA-REEXPANSION-001` remains separate and open; no root-cause evidence supports merging.
- Verification coverage: targeted regression passed. `cargo test -p modsec --lib --locked` currently has two failures in old observer tests expecting unknown bare assignment macros to fail at runtime; these expectations require native confirmation/correction, not weakened assertions. Other integration regressions, locked clean build, Clippy, fmt and coverage not yet completed.
