# DEFAULT-CROSS-PHASE-FALLBACK-001

- Category: semantic difference; status: fixed in the integrated change and paired against unmodified installed v3.0.17 for the minimal case.
- Scope: ordinary SecRule transformation selection for an explicit phase-2 rule when only a phase-1 SecDefaultAction supplies transformations.
- Origin: public issue #934, comment 7777725335; reproduction referenced commit `c1cf2c5da29f114ba5bfc58114d4d85ac825e2ee`.
- Expected/native observation: phase-1 default transformations do not implicitly transform a phase-2 ordinary rule.
- Rust prior observation: phase-1 transforms were appended as fallback even when phase-2 was explicitly selected.
- Regression: `crates/modsec/tests/default_transform_phase_selection.rs`, IDs 188201/188202. `pAtCh` does not match lower-case `patch` in phase 2 absent a local transform; same phase-2 rule with local `t:lowercase` matches. The test also confirms no phase-1 execution.
- Root cause/fix: removed phase-1 fallback from future transform selection; exact phase slot and local transforms remain.
- Paired evidence: `verification/gaps/DEFAULT-CROSS-PHASE-FALLBACK-001/` contains the shared `rules.conf` and `input.txt`, public-API Rust regression, public C++ API client, commands, version, and native outputs. Both implementations load/read those same physical rule and input files. Installed native reports v3.0.17; `/opt/modsecurity-v3.0.17.tar.gz` SHA-256 is `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. Both see no match during headers and only local-transform rule 188202 during body; 188201 does not match.
- Regression command: `cargo test -p modsec --test default_transform_phase_selection --locked`. Related Rust regressions: `late_default` (preceding ordinary rule, explicit phase-2 non-leak, missing-default error and local reset), `implicit_phase_default_transform` (implicit scheduling, chain control and before/after declaration physical fixtures), `default_action_crs`, `phase1`, and `action_update`.
- Scope/limits: the paired case covers the reported ordinary explicit-phase cross-fallback and local-only transform control. Broader variants are covered by the listed Rust regressions; this change does not claim native paired evidence for every variant or broad compatibility. Non-deterministic native unique IDs in `native-log.txt` are not compared; observed rule IDs and phase/event boundary are retained in the stable output.
- §6.4: no project-authored unsafe objects added or modified.
- §6.4: no project-authored unsafe objects added or modified.
