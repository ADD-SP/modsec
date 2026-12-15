# DEFAULT-ACTION-TX-SETVAR-001: phase defaults execute scalar TX assignments on matched rules

- Category: missing behavior; implementation underway.
- Scope: ordinary (non-chain) rules with numeric phase and `pass`/`log`; scalar literal `TX` assignment, increment, and deletion only.
- Discovered on: T-830 implementation checkout `4d0c6a30885dd7190cbdfcb770eab146ad2e7ec3`.

## Official observations

Designer agent agent-1948 measured installed unmodified public libmodsecurity v3.0.17 against Rust. Its artifact is `6ec7a61b-7f47-4e1b-a14a-2cccc065afad` (`T830-public-default-TX-assignments-evidence.tar.gz`, SHA-256 `ca4fa95df3304e9e1dfaff91a609a2a8c3be7250e1f43b439f9354270c833feb`), containing REPORT.md, probe source, exact fixtures, raw output and environment. All 19 configs loaded. Observations: default assignment runs only on matching rules; default runs after explicit same-rule assignment; default `+1` runs once per matching rule; misses do not change TX; `!TX` deletes a same-rule explicit value; phase-1 default does not affect phase-2-only rules; reused rulesets do not leak TX between fresh transactions. Probe scope was ordinary rules, explicit pass/log, no chains/children or internal instrumentation.

## Rust regression and implementation

`crates/modsec/tests/default_action_setvar.rs` preserves assignment/miss, repeated increment, explicit/default ordering, deletion, phase scope, fresh transactions, and rejected unsupported target/macro forms. Run with `cargo test -p modsec --locked --test default_action_setvar`.

The compiler stores supported literal scalar TX defaults in existing metadata and schedules them as ordinary typed `RuleAction::SetVar` actions after rule actions, so the existing matched-rule action executor governs application. Unsupported targets/macros are rejected rather than silently accepted. Chain/child semantics and relative action timing remain out of scope and are not inferred.

## Reviewer-accessible native evidence

The native probe archive is committed at `verification/evidence/T830-native-evidence.tar.gz` (SHA-256 `ca4fa95df3304e9e1dfaff91a609a2a8c3be7250e1f43b439f9354270c833feb`). It contains the measured fixtures, probe source, environment/version details, configure log, raw output and report. This in-repository copy makes the underlying evidence available to reviewers without artifact-service access.

On the current PR head, `RUSTFLAGS='-D warnings' cargo build --workspace --locked` completed successfully. No new dependencies or unsafe code are part of this evidence-access update.
