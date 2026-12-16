# DEFAULT-CROSS-PHASE-FALLBACK-001

- Category: semantic difference; status: fixed in this change, independent native confirmation pending.
- Scope: ordinary SecRule transformation selection for an explicit phase-2 rule when only a phase-1 SecDefaultAction supplies transformations.
- Origin: public issue #934, comment 7777725335; reproduction referenced commit `c1cf2c5da29f114ba5bfc58114d4d85ac825e2ee`.
- Expected/native observation: phase-1 default transformations do not implicitly transform a phase-2 ordinary rule.
- Rust prior observation: phase-1 transforms were appended as fallback even when phase-2 was explicitly selected.
- Regression: `crates/modsec/tests/default_transform_phase_selection.rs`, IDs 188201/188202. `pAtCh` does not match lower-case `patch` in phase 2 absent a local transform; same phase-2 rule with local `t:lowercase` matches. The test also confirms no phase-1 execution.
- Root cause/fix: removed phase-1 fallback from future transform selection; exact phase slot and local transforms remain.
- Verification: `cargo test -p modsec --test default_transform_phase_selection --locked`; related existing suites `implicit_phase_default_transform`, `tx_transformations`, and `ordinary_transformations`.
- Limit: paired native v3.0.17 observation and full scenario matrix remain to be independently recorded; no claim of completed differential verification.
- §6.4: no project-authored unsafe objects added or modified.
