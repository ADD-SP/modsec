# Runtime audit controls: T-2899

Author implementation evidence only; no independent result, Gap closure, §2.2
completion or full audit compatibility claim. Production measured revision:
`2e00a44ec05bbde5db26f72458230e77f51b2c71`, based on
`64959e3d4ecbd8db89079f006cc0b59e92613892`. No dependency or lockfile changes.

## Design and limits

Trace #1397 / `REG-ACTUAL-AUDIT-CTL-005`: original
`action-ctl_audit_engine.json#1` loads Off then enables auditing at runtime. Native
parser `src/parser/seclang-parser.yy:2745-2760` marks any loaded on/relevantonly
control active; `src/audit_log/audit_log.cc:210` uses that flag to initialize the
writer even when initially Off. Mark compiled actions before chain grouping and
rule removal. Transfer that immutable flag to RuleSet; only change the Off writer
initialization guard. Existing transaction-local selection, effective audit parts,
idempotency and typed failures remain unchanged. Merely loading the control does
not select a transaction. Both SecAction and SecRule actions are covered.

This is a general configured Serial/Concurrent writer change, not fixture/ID/path
recognition. Default non-opt-in execution still never opens configured paths.
Authorization uses the existing host-controlled private-root contract. Off-only
controls still do not initialize a writer. Missing connection facts remain a typed
serialization failure, not successful empty output. Predicate results, file presence,
logging return/error and supplemental serializer diagnostics are distinct facts.

Coordinate #1399 with agent-7027: JSON B/F/default serialization is disjoint and
not incorporated here. The six original `ConfiguredAudit(UnavailableRecord)`
cases remain unchanged. They are not the same root as this initially-Off writer.
Full §5.3 normalization, renderer equivalence and omitted facts remain unverified.

## Paired original and synthetic evidence

`baseline-evidence.tar.gz` is copied unchanged from T-2888 / #1397, task checkout
`5c9bd78e87b452e55a9c5a9418493dcde1115212`. It preserves original inputs, actual
files, phase returns, diagnostics and predicates at
`7b6ba7a2add39858cdfabdbfc9ed5231641d6b51`.
`paired-evidence.tar.gz` preserves the same eight screened ordinary originals at
the production revision above. No upstream input or expectation changed. Rust
adapter and paired scripts are exactly T-2888's granted checkout; only copied into
the disposable job workspace, not this PR's production or verifier sources.
Manifest includes versions, input/source/binary hashes, commands, linkage and
allowlisted environment. No oracle instrumentation, hooks or network/target traffic.
Each side uses disposable isolated roots. Complete inventory was not executed.

| Original | Native audit predicate | Rust before/after | After actual Rust file / phase |
| --- | --- | --- | --- |
| action-ctl_audit_engine #1 | pass | fail / pass | nonempty (652 bytes); completes logging |
| auditlog #5-9; issue-2000 #1 | pass (6) | fail / fail (6) | existing empty; typed UnavailableRecord |
| issue-2196 #1 | pass | pass / pass | existing empty; completes logging |

Native ctl record is 682 bytes; raw records differ and are retained, not normalized
or declared compatible. Supplemental UnsupportedSection(C) remains separately
retained. After result is **two Rust predicate passes, six failures** (native eight
passes); partial/unexecuted observables remain HELD. Author paired job
`job-0000000000005012`, archive artifact `ecc471f4-0da6-4f84-a405-b597d52969ca`.
An initial attempt (5011) executed pairs but failed final source archival because
scripts ran outside their repository root; its incomplete output is not used.

Reproduce in the offline Appendix A image, at the measured production revision:

```sh
# Copy exactly the granted T-2888 tool source tree into a disposable worktree:
cp -a /opt/tasks/T-2888/verification/modsecurity-regression/. verification/modsecurity-regression/
cp /opt/tasks/T-2888/verification/reference-regression/rust-replay/src/main.rs verification/reference-regression/rust-replay/src/main.rs
export CARGO_NET_OFFLINE=true
cargo build -p modsec-reference-regression-replay --locked
python3 verification/modsecurity-regression/paired.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression --ordinary-audit \
  --rust /workspace/target/debug/modsec-reference-regression-replay \
  --output /tmp/T2899-original-pairs
# Expected exit 1: six actual scored failures, not a tool fault.
```

`native.cpp` and `native.out` independently exercise 16 ordinary synthetic
Serial/Concurrent × on/relevantonly × standalone/miss/chain/removed cases using
pristine public v3.0.17. Columns: kind, mode, variant (0..3), file prepared,
nonempty file, logging return. All initialize; only standalone/chain write.
The program checks load errors and expected results (returns 1 for mismatch,
2 for invalid root/initialization/load failure). It is a bounded author client,
not an arbitrary-input generator or general compatibility judge.
Rust regression asserts the same initialization/selection/nonempty outcomes.

```sh
g++ -std=c++17 -Wall -Wextra -Werror verification/audit-runtime-control/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/T2899-native
root=$(mktemp -d /tmp/T2899-native.XXXXXX)
/tmp/T2899-native "$root"
CARGO_NET_OFFLINE=true cargo test -p modsec --lib configured_tests --locked
```

## Checks: command / revision / configuration / scope / result

All Cargo checks use locked dependencies, CARGO_NET_OFFLINE=true and inherited
Cargo flags/wrapper; no target deletion or routine clean. Production revision is
as above. Rust 1.100.1 (20ddd0171), rustfmt nightly 1.12.0 (cb1dc3302d), native 3.0.17.

- `cargo test -p modsec --lib configured_tests --locked`: 11 passed, including
  16-case matrix, transaction isolation, missing facts, authorization, existing
  storage/serialization/write failures and threaded appends (`targeted.log`).
- `cargo build -p modsec --locked`: passed; job 5009 build artifact
  `3f5e8965-2f80-452c-9764-6cc175eb4ee8`.
- `cargo test --workspace --locked`: passed, job 5009 artifact
  `a040f369-0e91-4d51-9eab-850342b2680e`, including §2.1 ordered reuse regressions.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: passed,
  job 5009 artifact `416300a8-dbea-4e40-b6c9-f50473e0c48a`.
- `cargo +nightly fmt --all -- --check`: passed, job 5009 empty log artifact
  `3433f82d-e038-4a20-8442-23889d0dca61`.
- Clean-container `cargo build -p modsec --locked`: passed without preheat or
  shared sccache (fresh target). Clean image initially lacked json-event-parser's
  offline index/cache; transferred the existing pinned local Cargo registry only,
  then reran successfully, no downloads/dependency edits. Log artifact
  `4d556791-84df-42b5-85bf-3df55ed46c4b`.

- `cargo llvm-cov -p modsec --lib --locked --summary-only -- configured_tests`:
  passed (11 tests). Targeted-only line coverage: 15.01% across the modsec library;
  this is not whole-suite or acceptance coverage (`coverage.log`), with no exclusions.

## §6 scope

No new/modified unsafe block, unsafe function, unsafe impl, FFI contract or
third-party version. Direct changes are safe compiler/RuleSet fields and writer
initialization. Indirect reachability expands for existing configured serialization
and filesystem writer APIs (initially-Off controls). Independent Safety must
assess affected safe entry paths, lifecycle, thread sharing and dependencies; no
claim that absence of new unsafe alone satisfies §6.4. Existing external FFI and
unrelated evaluator paths are unchanged, not independently re-proven here.
