# Public main #1410 composition

Tested code: f2a8e485443e4ad169bf998151a69db52d5c7266. Integrated public
main c796b2d5439975be9dea8c5e321856ba6953ab2b without textual conflicts.
Retains both originals/evidence sets, all six earlier harness resolutions and the
redirect/ordinary-message composition regression. Main adds actual completed
predicate debug observations; the ordinary renderer and configured-audit paths
remain separate. No new dependency, lockfile or unsafe change in this integration.

## Checks

Job job-0000000000005071 runs check.sh on exact code above, inherited Cargo
settings and CARGO_NET_OFFLINE=true. Separate command/config/version/log/outcome
files and unchanged original inputs/raw paired observations are in checks.tar.gz.
Artifact 673d582e-2800-4842-a2e3-1ed7ad18f2cd, SHA256
2419b66df47192d2f0256178e458624c5c28add53bda1db97a566be35441eb17.

Affected build PASS; message_logging 309 PASS; replay 11 PASS; Python known-answer,
negative and fault controls 69 PASS; workspace tests including section 2.1 and
doctests PASS; workspace all-targets Clippy -D warnings PASS; nightly fmt PASS.

Clean locked affected build PASS (32.29s), clean=true unpreheated container, no
shared sccache. Existing local Cargo cache/index supplied offline with SHA256
a0d2d5ee65daf2e7f4dbd3f2bcdd98d9f73fd64d281def5e269373206af845c9.
No network or dependency resolution change. clean-build.log records exact SHA,
versions, lock hash, command/config and fresh compilation. Artifact
bc77009c-a096-45ce-9e59-ef5c7d33ee55.

## Limits

Server original pairs: native6 pass, Rust5 pass/1 existing debug failure. Audit:
native8 pass, Rust2 pass/6 existing failures. Both paired commands exit1; job
wrapper success is not paired success. All 780 inventory records retained;
held/unselected records are not executed or credited. Complete comparisons remain
held. Previous evidence is not replaced. No gap closed, no complete compatibility
claim, section 2.2 NOT met. Prior exclusions (runtime/body-parser/intervention
records, arbitrary operators/chains and full log equivalence) remain. Independent
current-head reviews, itemwise direct/indirect safety assessment and merger
reconsideration are required; self-tests do not replace them.
