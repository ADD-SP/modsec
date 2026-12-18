# SECACTION-DEFAULT-BEFORE-DISRUPTION-001

- Category: missing functionality / effective action ordering.
- Status: open; implementation and author evidence recorded, independent/integrated verification pending.
- Found on `64959e3d4ecbd8db89079f006cc0b59e92613892`, during T-2894 host-observation reconciliation.
- Scope: ordinary SecAction with phase-default TX assignments and effective Deny/Drop/Redirect/Allow; defaults before/after declaration.
- Counterexample: `SecDefaultAction "phase:1,pass,nolog,setvar:TX.fruit=pear,setvar:TX.count=+1"` plus `SecAction "id:83100,phase:1,deny,status:418,setvar:TX.fruit=apple"`. Native logging-phase readback fruit=pear/count=1; pre-fix Rust public TX readback apple/missing count. Both deny418. Preserved before-test.log and exact matrix inputs/raws under `verification/secaction-order/evidence/`.
- Root cause: defaults appended after early-return disruptive action; existing non-disruptive default support was present, not generally missing.
- Fix: insert default assignments before final disruptive action for SecAction only; conditional SecRule unchanged. No dependency or unsafe contract changes.
- Permanent regression: `default_action_groups::default_action_setvar::secaction_default_assignments_precede_effective_disruption`, six disruptive variants, early/late defaults, repeated independent transactions, host outcome and public TX assertions.
- Related verification correction: SECACTION-HOST-OBSERVATION-001. Complete reproduction/environment/limitations in `verification/secaction-order/README.md` and bilingual counterpart. #1400 active redirect message retention is separate.
