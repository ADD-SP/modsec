# FILES_SIZES all-value target context projection

- Category: semantic difference; open, not fixed by T-2692.
- Found on: `fe6c832352647d388fe378bfca5f8def82a48df1`.
- Evidence: `verification/files-size-lifecycle/target-order.rules`,
  `target-order-native.txt`, `target-order-rust.txt`, `mixed.body`.
- Scope: ordinary bare FILES_SIZES regex match/capture and TX follow-up from
  three inert text parts herb=4, seed=3, herb=5. Native retained matched context
  is `FILES_SIZES:seed=3;capture=3`, Rust is `FILES_SIZES=4;capture=4`.
  The later TX read is consequently bare=3 vs bare=4. A keyed numeric rule
  also projects the literal selector's spelling rather than physical mixed-case
  name (native `FILES_SIZES:HERB=5`, Rust `FILES_SIZES:herb=5`).
- Root scope: all-value evaluation/context identity, separate from singular macro
  lookup (newest repeated key) and size publication addressed by T-2692.
- No changed assertion conceals this discrepancy; raw output is preserved.
  Native and Rust agree on the keyed macro=5, counts and each numeric value.
- Independent confirmation and all-value context repair remain pending.
