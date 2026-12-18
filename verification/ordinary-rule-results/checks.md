# Self-test evidence

Engine revision: `1626a2321fbeccfc714d5b1bdc85815c0a324939`.
Baseline: `72a6711b58d7353cdafdbf7d7ab3dac61b101c69`.
No source changes follow the engine revision; evidence-only additions follow it.
All Cargo commands use `CARGO_NET_OFFLINE=true`, inherited Cargo configuration,
and the existing lockfile. No dependency changes, network traffic or oracle
instrumentation. Native runtime reports 3.0.17; paired manifests retain the
archive checksum, compiler/library versions, configuration, source hashes,
allowlisted environment and exact commands. Raw debug data is not normalized;
comparison only checks bounded predicates and the adapter's declared fields.

| Check | Command / configuration | Scope | Outcome |
|---|---|---|---|
| Clean build | `cargo build -p modsec -p modsec-reference-regression-replay --locked` | Clean container, no preheat or sccache | Pass |
| Build | Same command | Job 5043, normal cached configuration | Pass |
| Tests | `cargo test --workspace --locked` | Entire assigned revision, including `phase1::three_independent_transactions` (§2.1) and 305 message_logging tests | Pass, 2655 tests including doctests |
| Clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | Workspace/all targets | Pass |
| Formatting | `cargo +nightly fmt --all -- --check` | Workspace | Pass |
| Adapter tests | `python3 -m unittest discover -s verification/modsecurity-regression -p 'test_*.py'` | Existing adapter's own tests/known-answer/fault controls | Pass, 67 tests |
| Original paired cases | README command | Two unchanged screened ordinary fixtures, both public APIs | Baseline Rust fails/native passes; repaired both pass |
| Synthetic pairs | README command below | Match/miss in each of phases 1–5, ten completed pairs | Both pass |
| Negative control | README command below | Impossible `Rule returned 9` predicate | Both fail, intended exit 1 |
| Coverage | `cargo llvm-cov -p modsec --test message_logging --locked --summary-only -- host_debug::ordinary_rule_results` | Three new normal/boundary/error tests only | Pass; 16.14% lines for whole crate under this narrow filter, not final acceptance coverage |

Clean container `707808eb-3426-4080-8462-eb9977133ddb` checks out the exact
engine revision. Its initial offline build could not resolve json-event-parser
because its registry cache was empty. Copied only the existing registry cache
from the routine container (archive SHA-256
`944f959b06d535aa53216efa0f140b9a0ecd48e524b921065d1947fc1d38faba`),
then reran successfully without cached target artifacts or sccache. No downloads.

Job `job-0000000000005043` contains the separate build/test/Clippy/fmt/adapter
exit statuses. Its initial coverage command misplaced the filter and failed
before running tests; the corrected command above passed. An exploratory local
variant run accidentally used the inherited old replay binary (all ten Rust
predicates failed); rebuilding the assigned revision fixed those failures.
Phase-four variants initially disabled response body access (both engines had
no predicate result); explicit `SecResponseBodyAccess On` made the intended
phase-four predicates execute on both. Initial and corrected observations are
retained, not counted as passed executions.

Permanent selected records include full raw and parsed public observations,
inputs and original assertions. The top-level adapter assertion remains `held`
with `partial_observables_not_full_compatibility`; per-side assertion results
are the claimed predicates, not complete §5.3 compatibility. No held record is
silently passed. The negative control is synthetic and intentionally fails.

Artifacts:

- `118455a4-0b6e-4d19-ae83-323c6605588b`: job checks/full original paired inventory.
- `d3b41658-c370-4ee2-b8c7-e2c57d8dfa59`: full baseline raw pairs/build logs.
- `f141b2ec-8356-4b6b-ae06-ff3df90fb050`: clean locked uncached build log.
- `a61d754f-b2b6-4f1a-bb35-fe452af79606`: corrected coverage, synthetic pairs,
  intentional negative control and initial failed observations.

## Synthetic reproduction

These synthetic fixtures are distinct from the unchanged upstream inputs.
Use a fresh output directory each time. Expected exit codes are 0 and 1.

```sh
CARGO_NET_OFFLINE=true cargo build -p modsec-reference-regression-replay --locked
CARGO_NET_OFFLINE=true python3 verification/modsecurity-regression/paired.py \
  verification/ordinary-rule-results/inputs --execute-file synthetic-phases.json \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/t2910-phases
CARGO_NET_OFFLINE=true python3 verification/modsecurity-regression/paired.py \
  verification/ordinary-rule-results/inputs --execute-file fault-control.json \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/t2910-control
```

No new comparison tool was introduced. No complete logging, chain, multiMatch,
disruptive-action diagnostic compatibility or safety proof is claimed. §2.2 is
NOT met. Independent review, safety scope assessment and merge decision remain
required; the stable gap remains open.
