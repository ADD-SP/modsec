# Composed source defaults for later phases

- **ID/category/status:** COMPOSED-DEFAULT-PHASE-001 / compatibility difference / fixed in PR #989; awaiting independent review and merge.
- **Scope:** `Engine::load_sources_composed`, supported pass/log default-action transformations indexed by phases 1–5. Does not claim support for additional action or transformation kinds.
- **Observed at:** base `3ef2a0e814bbc7619d233ab61e79304bdee655d3`; implementation under measurement `30d63fa2eccfb95a8e576fe80efe22a5e3b7c84d` (PR head additionally includes phase-isolation test at `8552c1e1c86917da2057ae620c8a5594e7859a7b`).
- **Reference:** installed unmodified public ModSecurity v3.0.17, runtime `whoAmI` and `pkg-config` verified; source-built Rust clients compiled from the exact before/after checkouts.
- **Reproducer/evidence:** [`paired-before-after-source-only.tar.gz`](paired-before-after-source-only.tar.gz), SHA-256 `b29929b10c18707ef35f150f5d24d217f350427bae5ad9f94ad620a68399f989`. Its `REPORT.md` gives commands, versions/provenance, constraints and limitations. It retains exact physical fixtures and byte-joined controls, Rust/native client source, per-invocation raw ordered stdout/stderr/exit status, build logs, normalizer and reproduction scripts. Archive is source/text only (no binaries or cache).

## Reproduction and observations

In the prescribed `kon-modsec:swarm-v2` environment, restore the archive as `D`, provide clean repository checkouts at the two recorded SHAs and run:

```sh
bash "$D/reproduce.sh" >"$D/run.out" 2>"$D/run.err"
```

This source-builds the clients, reads the same physical files for repeated public loads and for the literal-byte-concatenated joined control, and checks retained ordered `(id,msg,logdata,tags)` observations at each phase. It captures 54 final invocations (18 configurations × native/before/after): all succeeded. At base, 8/18 configurations differed: the composed phase-2+ cases were rejected; native accepted them. After the change, acceptance and ordered retained observations matched in 18/18. Joined controls with duplicate same-phase defaults were rejected by native and both Rust versions. The matrix covers phase 2–5, phase separation, transforms on either side of a physical-unit boundary, noncommuting declaration order, local per-rule `t:none`, continued declarations, and positive/negative fruit-label controls.

This is finite synthetic offline evidence, not an independent review or proof of full compatibility. See archived report for exact per-case observations and boundaries. No intervention behavior, body/response variable behavior, audit delivery, or unsupported action kinds are claimed. `SecDefaultAction` containing `t:none` remains rejected; it is not treated as a supported reset.

## Cause and repair

Previously, composed loading accumulated supported transformations only as the phase-1 default. v3.0.17 applies each phase's applicable defaults across the loaded rules, including declarations later in the composed source sequence. The implementation now accumulates those existing supported declarations by phase and emits phase-specific defaults in source/declaration order; the existing allowlist and validation remain in force. Permanent typed regression: `cargo test -p modsec --test composed_sources --locked` (including phase isolation, ordering and reset coverage).

## Safety scope

No project-authored `unsafe` code or FFI was added or modified by this change; §6.4 object evidence is not applicable.
