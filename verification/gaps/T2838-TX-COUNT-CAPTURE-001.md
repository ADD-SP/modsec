# T2838-TX-COUNT-CAPTURE-001

- Category: semantic difference; status OPEN.
- Observed baseline: `f0f4cdafcf2447e3d4be0454cd8eaad6e0a6c284`.
- Reproduced during T-2838, still present in `67448a131d21fb960dfb8f6996001227701e7f84`.
- Scope: preexisting accepted `&TX:fruit @rx ^([0-9]+)$` with `capture`.
  Missing TX member counts as zero. Native logs `0|0|0` for
  `MATCHED_VAR|TX.0|TX.1`; Rust logs `0||`.
- Root cause: separate `RuleCondition::TxCount` regex dispatch does not commit
  capture ranges. Distinct from RequestCount admission repaired in T-2838.
- Evidence: `verification/regex-count-admission/exploratory/tx-capture.*`.
  Run the two clients from that directory's parent README against the `.conf`
  with URI `/`. No instrumentation or external traffic.
- Fix and independent verification: HELD. Not included in T-2838's repair claim.
