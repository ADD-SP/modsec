# modsec

A native Rust rule engine aiming for compatibility with ModSecurity v3.0.17 and OWASP CRS. The engine is under active development; this repository also contains an **offline official-suite adapter** under `verification/official`. The adapter preserves test inputs and assertion metadata and collects observations. It is not, by itself, a compatibility verdict or a claim that the full official suite passes.

Chinese documentation: [README.zh-CN.md](README.zh-CN.md).

## Entry points

| Entry point | Purpose |
| --- | --- |
| `verification/official/src/main.rs` (`official-adapter`) | Import unit/regression JSON into JSONL records and ingest reference/candidate observations into assertion ledgers. |
| `src/candidate_unit.rs` (compiled as an isolated scratch executable) | Directly exercise candidate public operator/transformation APIs; it is not linked into the production workspace. |
| `src/candidate_regression.rs` (scratch executable) | Synthetic candidate transaction/lifecycle self-test, not an official-corpus runner. |
| `unit_reference.cpp` | Persistent reference unit-test executor, compiled against installed ModSecurity. |
| `src/header_reference.cpp` | Reference transaction/header probe used only by synthetic self-tests. |
| `scripts/run-reference-unit REPOSITORY_ROOT` | Compile reference executor, import and execute language-unit corpus. |
| `scripts/run-reference-header-selftest REPOSITORY_ROOT` | Compile and run synthetic reference acceptance/rejection/error checks. |
| `scripts/run-candidate-unit ENGINE_WORKSPACE OFFICIAL_TEST_ROOT` | Build candidate adapter externally and execute all discovered operator/transformation records. |
| `scripts/run-candidate-regression-selftest ENGINE_WORKSPACE` | Synthetic candidate integration assertions only. |

Run scripts from any current directory; they resolve the repository from their own path. Build/import-only alternative: `cargo run --locked --manifest-path verification/official/Cargo.toml -- --unit PATH...`, `--regression PATH...`, or pipe JSONL to `--ingest`. `--unit` recursively imports JSON test files; the official language tree is `/opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests/{operators,transformations}`. The distinct upstream unit directory is `/opt/modsecurity-3.0.17/test/test-cases/unit`. Regression fixtures are under `test/test-cases/regression`.

## Reproduction and safety boundary

Reference unit reproduction (runs official test inputs):

```sh
verification/official/scripts/run-reference-unit "$PWD"
```

The candidate regression self-test covers successful live engine phases, multi-transaction correlation, and a real transaction phase failure. Its public test extension returns an ordinary error from an action during RequestBody after RequestHeaders has logged; the test checks the retained server log, exact stage sequence/count, execution-error status, failing-stage error, and absence of later stages. Run `verification/official/scripts/run-candidate-regression-selftest /tmp/engine` to reproduce; it builds/tests the isolated runner and checks the synthetic JSONL integration fixture. This benign synthetic case is adapter evidence only, not official-corpus or compatibility evidence.

Synthetic-only checks:

```sh
verification/official/scripts/run-reference-header-selftest "$PWD"
verification/official/scripts/run-candidate-regression-selftest /tmp/engine
```

Candidate language corpus pipeline (consumes test corpus; never edits it):

```sh
verification/official/scripts/run-candidate-unit /tmp/engine /opt/modsecurity-3.0.17/test/test-cases
```

`OUTPUT_DIRECTORY=/tmp/results` preserves generated JSONL intermediates; otherwise temporary files are removed. The candidate executable is built in scratch storage, and its own lockfile is `candidate-unit.Cargo.lock`. For standalone reference C++ fixture compilation, see `docs/harness-inventory.md`; linking uses the installed `/usr/local` ModSecurity and system PCRE2, YAJL, XML2, MaxMindDB, and fuzzy libraries as applicable.

Do not point these tools at external services or send traffic. The reference runner accepts local JSONL/stdin only. Never edit the upstream test inputs or expectations. The candidate adapter's unsupported/resource-dependent operations and unobservable assertion fields remain `pending`; an emitted observation means only that an adapter returned data. Regression execution and reference/candidate comparison are not implied by importing. Synthetic fixtures are explicitly separate from official cases.

Run the standalone offline reference-unit adapter smoke test with `python3 verification/official/tests/test_reference_unit_synthetic.py` from the repository root. It builds the adapter, compiles the local reference fixture, and checks valid/malformed/valid synthetic JSONL row cardinality and identities; it does not execute the official corpus.

## Limits and status

The adapter preserves raw source references, ordered JSON members, byte-decoded unit values, expected assertions and provenance. Assertion outcomes are per-side and per-assertion; they are not collapsed to a case pass. Internal-only, unsupported, missing, or unobserved facts must remain pending or explicitly classified. It does not yet provide complete regression execution, an independent reviewed differential verdict, CRS coverage, randomized grammar testing, or final compatibility evidence. The detailed source inventory, known unsupported observations, dependency evidence, and reproduction notes are in [`verification/official/docs/harness-inventory.md`](verification/official/docs/harness-inventory.md).

The adapter Cargo package is private (`publish = false`). Its checked-in lockfiles pin tooling dependencies; see inventory for crate publication-age checks and audit/deny results. These checks are scoped to the stated lockfiles and check date, not evidence about an arbitrary future lock update.

Dependency correction: candidate runner locks now pin eligible `getrandom 0.4.3`; the previously present `0.4.4` was only 163.81 hours old at introduction and was ineligible under §6.3, not waived. See the inventory for scope and details.
