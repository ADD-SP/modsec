# URLENCODED_ERROR composition follow-up

Code and tests: `7acdb7d9c1903ff5bda3b97096909534998e5afb`, tree
`f9a349406f88c32fd1162dfd962b9807665227a4`. Integrated baseline:
`805fc99e3aa21e535d4261e0041a30a066767040`. This follow-up merges that
baseline and adds one grouped regression for mode and retained-label composition;
there is no additional URLENCODED_ERROR production semantic change. The original
[report](REPORT.md) describes the design, original counterexamples, exact
exclusions and unchanged bilingual user documentation.

## Reproducible evidence

`composition-evidence.tar.gz` SHA256:
`5fbe774d437c008104976094c4d75ed3f63cdf76f0c52863adef4d37e1d849b7`.
Contains commands, versions, inherited configuration, native compile/link commands,
source snapshots, original-source hashes, raw paired records and check logs;
compiled helper executables are excluded. Extract outside the source checkout.
Job `job-0000000000004875` ran the composed revision; follow-up
`job-0000000000004879` ran remaining suites and the baseline failure control.
These are routine isolated containers, **not a new uncached build**. The initial
clean locked implementation build in REPORT.md remains applicable to unchanged
production code; the integrated locked build is separately recorded below.
No official sources, original inputs, expectations or verification tools were
modified; no instrumentation, external target traffic or private data was used.
Reference pkg-config/runtime version remains pristine Appendix A 3.0.17.

Commands are the original report's reproduction commands, using output directories
`/tmp/t2814-composition/original` and `/tmp/t2814-composition/minimized` and
selection `/tmp/t2814-composition/selection.json`; the archive records full argv.

- Original inventory: 780; selected and actually paired: seven unchanged
  `variable-URLENCODED_ERROR.json` cases. All seven agree on load acceptance,
  status, phase interventions and the available ordinary retained messages.
  Native original assertions: seven passed. Rust original assertions: **seven
  failed**, each for the required complete debug stream. The updated baseline
  adapter now explicitly checks this missing observable instead of holding that
  assertion as the earlier report did. Paired exit status is therefore 1, not a
  compatibility pass. No complete-log compatibility claim is made. Remaining
  773 originals are explicitly unselected, not counted as executed.
- Minimized cases: twenty paired, both sides' assertions twenty passed; sixteen
  executable partial-observable comparisons agree and four invalid-selector
  load rejections agree. Exit status 0. This does not count synthetic cases as
  originals or establish equivalence for unobserved fields.
- The new permanent test checks phase-correct error status with DetectionOnly,
  ruleEngine Off/On and macro-expanded retained labels using the public API.
  It adds no mode or label implementation and does not expand the feature scope.

## Separate engineering checks

All commands preserve inherited Cargo settings and run at the composed code SHA
above, except the explicitly identified baseline control. Raw logs retain every
command and result, including successes before a later command failed.

| Check | Command | Result |
|---|---|---|
| locked affected build | `cargo build -p modsec --locked` | passed |
| library | `cargo test -p modsec --lib ... --locked` (full argv in checks.log) | 329 passed |
| adjacent regressions | same invocation: audit_harness, default_action_groups | 75 passed; 71 passed, two pre-existing ignored tests unchanged |
| message regressions | same invocation: message_logging | 284 passed, two baseline mode tests failed; see below |
| remaining affected suites | `cargo test -p modsec --test request_body_contracts --test request_fields --test request_count --locked` | 60 + 171 + 187 passed, including the new grouped composition test |
| section 2.1 example | `cargo run -p modsec --example three_transactions --locked` | GET Continue / POST403 / GET Continue |
| nightly formatting | `cargo +nightly fmt --all -- --check` | passed |
| affected all-target Clippy | `cargo clippy -p modsec --all-targets --locked -- -D warnings` | passed |
| replay client build | `cargo build -p modsec-reference-regression-replay --locked` | passed |

The focused `cargo test -p modsec --test message_logging ctl_rule_engine --locked`
reproduces two failures at **both** the composed revision and untouched baseline
805fc99e: `rule_engine_ctl_outside_sec_action_remains_unsupported` and
`unsupported_rule_engine_ctl_values_remain_load_errors`. These still expect
mode syntax that the integrated mode implementation intentionally accepts to be
rejected. Two other filtered tests pass. This is a confirmed baseline test
expectation issue, reported to Driver for the mode owner; no unrelated test was
changed or suppressed here. Merge remains blocked pending owner repair and
rerun. No blanket all-regressions-pass assertion is made.

No workspace-wide rerun, new coverage measurement, randomized comparison,
independent native retest or complete original-log compatibility is claimed.
The Gap stays open pending applicable independent verification.

## Complete affected inventory (§6.2 and §6.4)

Relative to integrated baseline 805fc99e, no added/removed/upgraded direct,
transitive, build or dev dependency, Cargo manifest/lock change or new system
linkage. Reference libmodsecurity remains verification-only. Existing provenance,
licenses, source admission, security review and resource/threading contracts are
unchanged. Baseline-owned changes retain their own PR evidence; this report does
not independently approve them.

Direct/indirect unsafe functions or methods: none. Safe functions containing
unsafe: none. Unsafe impls including Send/Sync/generic impls: none. The six
changed safe production modules and their indirect FFI/invariant analysis are
listed in REPORT.md and remain unchanged by composition. No ABI, pointer,
callback, lifetime, ownership, destructor, synchronization or FFI precondition
change was introduced; static status bytes still traverse existing safe operator
interfaces. No affected dedicated-Safety object identified; not a safety proof.

## Refreshed integrated checks (supersedes earlier merge blocker)

The mode owner repaired the stale tests on main. This task merged baseline
`7c9afeb7a` in `b51c0d26012824c8db7d4ddb3af069b9733baa04`, preserving both
the incoming host-attachment tests and URLENCODED_ERROR tests. Commit
`4feb5cf27e4fa592fac09bfc1efa5afdc517d918` only orders those module declarations
for nightly rustfmt. No URLENCODED_ERROR semantics changed.

Source-only `refreshed-evidence.tar.gz` SHA256:
`06b0ad4cdbca3351260b7231cbfbcc4248691912276e499730d7bbddc306f80a`.
It retains all raw outputs, manifests, source snapshots, commands and failed
attempts. Jobs `job-0000000000004914` and `job-0000000000004917` provide
separately attributable results:

| Check | Revision | Result |
|---|---|---|
| clean=true isolated locked affected build, inherited Cargo settings | b51c0d260 | `cargo build -p modsec --locked` passed, uncached |
| ordinary affected build | b51c0d260 | same command passed |
| section 2.1 | b51c0d260 | `cargo run -p modsec --example three_transactions --locked`: GET Continue / POST403 / GET Continue |
| affected all-target Clippy | b51c0d260 | `cargo clippy -p modsec --all-targets --locked -- -D warnings` passed |
| nightly formatting | 4feb5cf27 | `cargo +nightly fmt --all -- --check` passed |
| focused tests | 4feb5cf27 | `cargo test -p modsec --lib --test request_body_contracts --test request_fields --test request_count --test audit_harness --test default_action_groups --test message_logging --locked` passed |

Actual test counts: library 331, request_body_contracts 63, request_fields 171,
request_count 187, audit_harness 75, default_action_groups 76 (two existing
ignored tests unchanged), message_logging 286. The grouped URLENCODED_ERROR
tests and previously failing mode tests ran and passed. The previous integrated
mode-test blocker is resolved by the owner's upstream changes, not suppressed.

The first refreshed test command named the nonexistent phase_diagnostics target
and executed no tests. Its corrected command above ran all intended existing
targets. Initial formatting failure was fixed by module declaration ordering;
formatting and tests were rerun first. Successful build/example/Clippy results
are reused because the sole subsequent source change is declaration ordering.

The replay client locked build passed at b51c0d260. Fresh native/Rust pairs at
that revision preserve the prior observation: seven unchanged originals load
and agree on the measured projection, native assertions seven pass, Rust
complete-debug assertions seven fail (paired exit 1); twenty synthetic cases
pass on both sides (exit 0). No full-log compatibility is claimed. Exact argv,
reference source hashes, native configuration/linkage and raw records are in the
archive; reference remains pristine local v3.0.17 without instrumentation.
No external target traffic occurred. The original Gap remains open; independent
current-head review and applicable mainline native verification are outstanding.

Relative to baseline 7c9afeb7a, the complete §6.2 and §6.4 inventories above and in
REPORT.md are unchanged: no dependency/manifest/lock/system-linkage changes;
no directly or indirectly affected unsafe object or invariant identified.
The merge preserved upstream changes, whose independent evidence belongs to
their original PRs. No workspace-wide rerun or new coverage claim is made.
