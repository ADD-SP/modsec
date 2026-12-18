# Current-main integration (T-2895)

Tested code: 2919f945b79c6d4564042937f0bb697e0b9ef05c; public main:
e5b0e08cb00186f22fab5a7136c9457b0077ad15. This supersedes the integration
baseline, not the original evidence. All earlier inputs/results remain unchanged.

## Resolution and scope

Addresses public blockers 7838407624 and 7838650512. Merge f60813d6e reconciles
the newer evaluator overlap: retain main's active redirect disruption flag AND
this PR's unconditional provenance field. lib.rs merged automatically, preserving
append-session and persistent-IP metadata APIs alongside ordinary log rendering.
The six earlier harness resolutions are retained. Test eda8632f adds composition:
an ordinary SecAction followed by an active redirect must return a whole-stream
typed unsupported error, not partial text; an independent nonredirect transaction
still renders its real unconditional record. Further main integration is in
2919f945. No dependencies/lockfile or unsafe changed in this PR's own delta.

## Checks and reproduction

Job job-0000000000005052 on the exact tested SHA above. Run check.sh from a
checkout with the local v3.0.17 installation. CARGO_NET_OFFLINE=true, inherited
Cargo settings; commands, versions, configuration, results and raw paired frames
are separate files in checks.tar.gz. Archive artifact:
8328dd3b-a409-45d0-9e47-b68dc210a709, SHA256
ddfdbb1efa38ee9df77d4e0fe4f0e27de730fcd9239bdec483f76f0f93fd171b.

- Affected locked build: PASS.
- message_logging: 305 PASS, including new composition regression.
- Replay: 11 PASS; Python tool controls: 69 PASS (known-answer/negative/fault).
- Workspace tests including section 2.1 and doctests: PASS.
- Workspace all-targets Clippy -D warnings: PASS.
- Nightly workspace fmt: PASS.

Clean locked build: clean=true container, no preheat/shared sccache, exact tested
SHA, CARGO_NET_OFFLINE=true cargo build -p modsec-reference-regression-replay
--locked: PASS (24.29s). Existing local registry cache/index supplied offline;
no network, dependency changes or re-resolution. Supply archive SHA256
a0d2d5ee65daf2e7f4dbd3f2bcdd98d9f73fd64d281def5e269373206af845c9.
clean-build.log records revision, versions, lock hash and actual fresh compilation.
Artifact bda85ab0-90e1-4705-9839-057a1bc73ad5.

## Non-green original results and limits

Server mode: six paired attempts, native6 pass / Rust5 pass +1 existing debug
failure. Audit mode: eight attempts, native8 pass / Rust2 pass +6 existing failures.
Both commands exit1. Inventory has 780 records; held/unselected records are NOT
executed or credited. Raw original inputs/expectations, observations and per-case
outcomes are in the archive. Complete comparisons remain held. All prior scope
exclusions apply; no gap closed, no full compatibility claim, section 2.2 NOT met.
This evidence-only commit reuses exact tested source checks. Independent current-
head review, itemwise safety impact assessment and merger decision are required.
