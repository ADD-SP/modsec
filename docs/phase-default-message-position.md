# Phase-default message position compatibility

Native ModSecurity v3.0.17 retains phase-default `msg` for ordinary explicit-phase SecRule and SecAction declared before or after the default; explicit message wins. Rust previously inherited during statement parsing, and SecAction lacked completed metadata projection. The fix projects final phase metadata after compilation only when there is no explicit message. No transform, scheduling, logging policy, mode or target behavior changes.

## Original and controls

Differentiate with an explicit phase-1 rule and SecAction before `SecDefaultAction "phase:1,pass,msg:'default apple'"`; both should retain `default apple`. Reverse declaration order; add explicit `own pear` (must win), a phase-2 default (must not apply), and no-default control (must not invent a message). Use benign fixed fruit labels and fresh transactions.

Native evidence: installed unmodified v3.0.17, 21 fixtures × 3 fresh transactions, all accepted. Rule inherited apple before/after; explicit pear won. Missing-message SecAction retained no record without a matching default. Evidence artifact ffdee1dc-6916-44a2-a82c-c20b3afc006b, archive SHA-256 677883aa4cff41adcfdc9180db06619ec01c20d1554802fece46f745dbd1fea1.

Regression: `cargo test --locked -p modsec --test message_logging rule_messages::late_phase_default_message_projects_to_rules_and_secactions -- --exact`. This test has not itself been run against native; that limitation is retained.
