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
