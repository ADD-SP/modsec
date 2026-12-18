# VERIFY-CHECKSUM-001

- Category: missing functionality; status: partial implementation, independent confirmation pending.
- Baseline: `d5299ef1dba7061db57e39222aa986e0bbfc9c1e`; task: T-2763, coordinated with T-2761.
- Root cause: compiler had no built-in verification/checksum operator admission or execution.
- Implemented scope: `verifyCC` fixed regex, full-subject overlapping byte search, Luhn, capture TX.0, negation and transformed input.
- Remaining: `verifySSN`, `verifyCPF`, `verifySVNR` explicitly reject. Native load-only acceptance observed; native execution held. Their distinct search semantics remain unimplemented.
- Evidence / exact ordinary inputs / public client: `verification/T2763/`.
- Reproduction: commands and limitations in `verification/T2763/README.md`; permanent unit tests in `regex::tests::verify_cc_*` and transaction/load tests in `tests/phase1/verify_cc.rs`.
- No claim of complete operator-family compatibility or independent confirmation; full logging/phase alignment and alternate PCRE1 profile held.
