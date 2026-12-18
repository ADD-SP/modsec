# T2895 author evidence

## Design and scope

Expose ordinary text from actual ordered retained facts, rather than projecting
message strings alone or reconstructing context in the assertion adapter. Reject
the whole projection on missing/unsupported facts or disruptive records. Share
native H formatting while keeping ordinary delivery selection separate. Retain
new method-unconditional explanation in production. Feed the complete result to
the existing REG assertion adapter, loading original rule source labels and lines.
No expected text enters production or replay rendering. No original fixture changes.

The implementation base is merge 64959e3d4ecbd8db89079f006cc0b59e92613892.
#1397 is configured audit-file work, not this ordinary stream. This change touches
the common replay/observation transport; no configured audit-file credit is taken.
No dependency/lockfile changes (§6.2 not newly triggered). No unsafe added or
modified. §6.4 review must assess existing indirect objects independently; the
renderer uses retained facts and does not change FFI caller conditions. Shared
native H formatting and unconditional explanation are included in regression scope.

## Reproduction and actual outcomes

See root `ordinary-server-text.md` for exact commands and boundaries. `manifest.json`
retains command, Rust/native versions, binary/source/lockfile hashes, compiler and
allowlisted environment metadata. `selected-results.jsonl` preserves six selected
original inputs/expectations, complete actual raw frames, assertions and partial
comparisons. The two original source files are byte-for-byte copies, identified
by SHA256 in each row. All other inventory records remain held in the full archive.

Five escaped-quote original cases pass both sides including their nonempty
error_log predicates. The no-match method case produces empty ordinary text on
both, but its separate original debug assertion FAILS on Rust. The paired command
exits 1 as required; no expectation or outcome is altered to make it green.
`REG-ORDINARY-SERVER-TEXT-001` and the parent server/debug gaps remain open.

Initial full archive: artifact 3c919be2-6902-466a-a696-f23ca5fb3263,
SHA256 a4cf1427979ca1959dfb97b61b69b23068dc63959bfc534e6e12861a118027e8,
job job-0000000000005018, code 7cf11cb73ec85f083f53ea32c0c411e38d7565ba.
The job wrapper exits 0 but individual exits are independently recorded:
build 0, focused 0 (3 tests), workspace 0 (including phase1 §2.1 and doctests),
Clippy 101 (sliced-string lint, subsequently fixed), nightly fmt 0, Python 0
(64 tests including actual known-answer/negative/fault controls), measured 1
(the debug failure above), llvm-cov 0. Focused-only line coverage is 15.77% of
modsec (not full-suite coverage, not acceptance coverage).

On code dce807761107d03be1062bf3650fe1a625a61763 the byte-slice lint fix
passes affected focused tests (3), Clippy all targets for both changed crates,
and nightly workspace fmt. The clean locked offline affected build passes in
clean container 94751f0e-5bd6-4c71-b146-eaa6f432fc87: original revision 7cf11cb73
plus the sole exact dce807761 source change. No preheat/shared sccache was used.
Initially its offline registry lacked json-event-parser; supplying the existing
local registry cache/index archive resolved that environment fault without
network or dependency changes. Inherited Cargo flags are retained throughout.
Raw logs are in the supplementary evidence archive reported on the PR.

Known-answer controls exercise actual paired full ordinary streams for method
streq, unconditionalMatch, SecAction and query contains. Only unique_id is
normalized per transaction. Negative absent predicates fail both; unsupported
regex and disruption stay held. These are tool correctness controls, not added
original REG passing counts. Runtime diagnostics, arbitrary operators/chains,
intervention text, configured audit destinations and complete §5.3 equivalence
are excluded; §2.2 is not met. Independent review/retest remains pending.

The checked-in selected results/manifest are a fresh actual rerun on
**dce807761107d03be1062bf3650fe1a625a61763**, with the same 5-pass/1-debug-fail
outcome. Initial archive above preserves the earlier failure and full inventory.
