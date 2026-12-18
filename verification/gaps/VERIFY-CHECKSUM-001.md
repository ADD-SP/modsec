# VERIFY-CHECKSUM-001

- Category: missing functionality; status: partial implementation, independent confirmation pending.
- Baseline: `d5299ef1dba7061db57e39222aa986e0bbfc9c1e`; task: T-2763, coordinated with T-2761.
- Root cause: compiler had no built-in verification/checksum operator admission or execution.
- Implemented scope: `verifyCC` fixed regex, full-subject overlapping byte search, Luhn, capture TX.0, negation and transformed input.
- T-2786 extends valid-regex loading/execution to `verifySSN`, `verifyCPF`, `verifySVNR`; fixed native suffix searches, reverse full/group candidate ordering, capture TX.0, negation and transforms. Native SVNR accepts repeated-eight/repeated-nine values; retained deliberately.
- Fix implementation: `20612c0374249a0f5a9be4da88c1a12fc9ada5a8`; discovery baseline `da3a5173b552570f4a17e6f3c827643c5d0917cb`. Root cause: missing compiler admission and distinct candidate/checksum policies, not ordinary regex matching.
- Reproducible raw inputs/results and commands: `verification/T2786/`; permanent regressions remain in the shared `phase1/verify_cc.rs` module and `regex::tests::remaining_verification_checksums_and_byte_boundaries`.
- Malformed-pattern admission repaired at `554305b906996bfeae460b543471973691c584d6`: SSN/CPF/SVNR retain compile errors instead of rejecting load; CC/rx unchanged. Root cause was incorrectly sharing verifyCC compile-validation policy. Native 35-case load-only evidence: verification/T2786/admission.*. Permanent load/protective-error regression: remaining_checksums_admit_invalid_patterns_without_substitution. Independent confirmation and native invalid-pattern execution HELD. Remaining OPEN: Non-progressing capture patterns, PCRE1, resource-error/log parity and independent confirmation HELD. This is a partial implementation, not gap closure.
- Evidence / exact ordinary inputs / public client: `verification/T2763/`.
- Reproduction: commands and limitations in `verification/T2763/README.md`; permanent unit tests in `regex::tests::verify_cc_*` and transaction/load tests in `tests/phase1/verify_cc.rs`.
- No claim of complete operator-family compatibility or independent confirmation; full logging/phase alignment and alternate PCRE1 profile held.

## Negated capture side effects (T-2786)

- Discovery baseline: `d22d2a9ce7a9375ea74fbce1f2781d7fb87a53da`.
- Native negated verifyCC with capture and tiny synthetic `18` publishes TX.0,
  despite rule nonmatch: downstream status 411. Rust retained seeded TX.0,
  downstream status 413. All raw rules/inputs/results and regression logs:
  `verification/T2786/negated*`; commands in that directory README.
- Root cause: captures were delayed until successful rule evaluation and negated
  scalar dispatch discarded positive captures. Common regex operand execution
  now publishes checksum TX.0 before negation when capture is enabled.
- Repair: `c5fedece583d375b8e41b1e7cbb9c443d1a7b369`. Permanent regression:
  `verify_cc::negated_checksums_publish_capture_before_rule_negation`, covering
  all four operators, absent capture, no-match, trim, stale slots and isolation.
- Independent confirmation and broader target/chain/multiMatch interactions:
  HELD. Status remains OPEN/partial, not closed by self-tests.
