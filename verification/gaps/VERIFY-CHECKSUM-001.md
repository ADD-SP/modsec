# VERIFY-CHECKSUM-001

- Category: missing functionality; status: partial implementation, independent confirmation pending.
- Baseline: `d5299ef1dba7061db57e39222aa986e0bbfc9c1e`; task: T-2763, coordinated with T-2761.
- Root cause: compiler had no built-in verification/checksum operator admission or execution.
- Implemented scope: `verifyCC` fixed regex, full-subject overlapping byte search, Luhn, capture TX.0, negation and transformed input.
- T-2786 extends valid-regex loading/execution to `verifySSN`, `verifyCPF`, `verifySVNR`; fixed native suffix searches, reverse full/group candidate ordering, capture TX.0, negation and transforms. Native SVNR accepts repeated-eight/repeated-nine values; retained deliberately.
- Fix implementation: `20612c0374249a0f5a9be4da88c1a12fc9ada5a8`; discovery baseline `da3a5173b552570f4a17e6f3c827643c5d0917cb`. Root cause: missing compiler admission and distinct candidate/checksum policies, not ordinary regex matching.
- Reproducible raw inputs/results and commands: `verification/T2786/`; permanent regressions remain in the shared `phase1/verify_cc.rs` module and `regex::tests::remaining_verification_checksums_and_byte_boundaries`.
- Remaining OPEN: native admits invalid regex `(`, Rust rejects; native invalid-pattern execution HELD. Non-progressing capture patterns, PCRE1, resource-error/log parity and independent confirmation HELD. This is a partial implementation, not gap closure.
- Evidence / exact ordinary inputs / public client: `verification/T2763/`.
- Reproduction: commands and limitations in `verification/T2763/README.md`; permanent unit tests in `regex::tests::verify_cc_*` and transaction/load tests in `tests/phase1/verify_cc.rs`.
- No claim of complete operator-family compatibility or independent confirmation; full logging/phase alignment and alternate PCRE1 profile held.
