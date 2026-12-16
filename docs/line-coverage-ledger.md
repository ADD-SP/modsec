# Unexcluded line-coverage source ledger

This declarative ledger describes how to interpret an integrated `cargo llvm-cov` unexcluded line export; it is not a coverage result, line count, threshold claim, complete accounting or acceptance. Earlier source inventory was run at `6c21f40807a142bd8d0899fb9b682f1e4c16e15f`; the static tracked-file inventory and manifest snapshot below was refreshed at printed checkout `9ff2af01407f76338987a72ee2164aadb55d1713`. Re-run and refresh on source/workspace changes.

## Membership, scope and anchors

Membership is tracked, maintained project-authored source potentially belonging to a reporting scope. It is not LLVM executable-line membership: declarations with no executable lines may not enter the denominator; files/languages may be absent without instrumentation. Never infer exclusion from absence. Ranges can overlap between scopes; de-duplicate project totals by normalized source path and line.

| Scope | Paths and auditable symbols / boundaries |
|---|---|
| Core rule engine | `crates/modsec/src/`: `compile.rs` (`compile` and compilation helpers), `evaluate.rs` (`request_headers` and evaluation helpers), `statement.rs` (`parse_config`, directive/rule parsing), `action_list.rs` (`parse`), `target_list.rs`, `variables.rs`, `collections.rs`, `state.rs`, `fields.rs`, `sources.rs`, `defaults.rs`, `validation.rs`; also `clock.rs`, `detector.rs`, `extension.rs`, `lib.rs`, `process_clock.rs`, `source_map.rs`. Core membership deliberately includes modules omitted by narrower scopes. |
| Lexer / parser | `lexer.rs`: `Token`, `Lexeme`, `lex`; `statement.rs`: `parse_directive`, `parse_config`, `parse_component_signature`, `parse_target_update`, `parse_tag_target_update`, `parse_msg_target_update`, `parse_action_update`, `parse_action`, `parse`; `compile.rs`: `compile` and parse-to-compiled-model functions. These files mix other concerns; attribute only relevant function line ranges, not whole files. |
| Operators / transformations / actions | `operators.rs`: `IpMatch`, `IpNetwork`, `StringOperator`, `NumericOperator`, and their match/negate implementations; `transformations.rs`: `PreparedTransformation`, `prepare_registered`, `apply_prepared`, `apply_prepared_sequence`, `Transformation`, `apply_transformations`, `apply_transformations_with_map` and concrete transformation helpers; `action_list.rs`: `Entry`, `parse`; `statement.rs`: `parse_action`, action declarations; `evaluate.rs`: `apply_rule_transformations` and action execution helpers. Overlaps core and lexer/parser where relevant. |
| FFI | Rust wrappers `regex.rs` (`Regex`, `Regex::new`/matching methods), `xml.rs` (`select`, XML node helpers), `multipart.rs` (parser entry and helpers), `request_body.rs` (body processor dispatch), `request_body_buffer.rs` (buffer APIs), `cookies.rs` (`Cookie*` parsing/iteration), `phrase.rs` (phrase lookup); `crates/modsec/build.rs`; C wrapper/source `crates/modsec/vendor/libinjection/src/**`. For mixed files use function-level source line ranges around foreign declarations, calls, conversions and resource handling; paths alone do not assign all lines to FFI. Vendor is separately third-party, not project-authored FFI scope. |
| Verification tooling | Maintained tool implementations: tracked code and manifests under `verification/crs_offline/`, `reference-regression/`, `unit-replay/`, `unit-inventory/`, `enrollment-readback/`, `ordinary-labels/`, plus root `verification/native_query_phase.cpp`, and maintained standalone tool sources under `probes/`, `paired-json-fruit/`, and named targeted verification directories. Include Rust, C/C++, Python and build/config code; verify each path's role rather than use workspace membership. `crs_offline/test_*.py`, Rust test sources and tool tests are test code, not production tool implementation, but are project-authored executable code and must be reported separately if the report includes tests. |
| Other project-authored executable code | All tracked Rust unit/integration/doc tests (including `crates/modsec/src/**/tests` and `crates/modsec/tests/**`), Rust examples, build scripts, and tracked code outside the scopes above. Enumerate via Git; do not infer from workspace members. Classify tests/examples/build code separately from maintained runtime/tool code. |
| Third-party, archives and evidence | `crates/modsec/vendor/**` is third-party; identify separately and do not silently omit. `verification/evidence/**`, `verification/gaps/**`, `verification/**` archived `.tar.gz`, `.raw`, `.log`, `.txt`, fixtures, copied upstream tests and snapshots are evidence/data/archive, not automatically maintained executable project code. Classify by path and file role; executable scripts in these trees require an explicit evidence-vs-maintained-tool designation. Other third-party or generated code must likewise be called out with provenance. |

File membership is explicit through the tracked inventory process below, while this initial ledger is a scope declaration, not a claim that every path was semantically or line-range reconciled. Exact line ranges are checkout-dependent: record `nl -ba` ranges alongside these stable symbol anchors in any measured report, refreshed against that report's SHA. LLVM alone cannot establish maintained-vs-archive status, ownership, generated provenance, language instrumentation coverage, semantic scope, executable denominator, or feasibility of uncovered lines. Missing evidence includes an integrated line export, toolchain/configuration details, line-level normalized ownership mapping, generated-source provenance and full path-by-path role review. No build or coverage run was performed.

## Repeatable static inventory and actual results

From the repository root, at the ledger's pinned checkout (or refreshed SHA):

```sh
git rev-parse HEAD
git ls-files '*.rs' '*.c' '*.h' '*.cpp' '*.cc' '*.py' '*.sh' 'Cargo.toml' 'build.rs' '*/build.rs' > /tmp/coverage-source-paths
wc -l /tmp/coverage-source-paths
git ls-files crates/modsec/src
git ls-files verification
git ls-files '*.rs' '*.c' '*.h' '*.cpp' '*.cc' '*.py' '*.sh' 'Cargo.toml' 'build.rs' '*/build.rs' | grep -E '(^|/)(vendor|third_party|evidence|probes|gaps)(/|$)'
rg -n '^(pub )?(async )?(unsafe )?(fn|struct|enum|trait|impl|mod) ' crates/modsec/src --glob '*.rs'
```

Recorded run at `6c21f40807a142bd8d0899fb9b682f1e4c16e15f`: selector produced 556 paths (201 `crates/`, 354 `verification/`, one root `Cargo.toml`); `verification/` had 2,583 tracked paths. At refreshed checkout `9ff2af01407f76338987a72ee2164aadb55d1713`, the same selector produces 622 paths (206 `crates/`, 415 `verification/`, one root `Cargo.toml`); `verification/` has 3,489 tracked paths and 307 selector hits in vendor/evidence/probes/gaps. These are static inventory counts, not coverage counts. Root workspace manifests name `crates/modsec`, `verification/unit-replay`, `verification/reference-regression/rust-replay`, `verification/reference-regression/ordinary-labels`, and `verification/enrollment-readback`. `configured-separator-pair` has a standalone manifest; remaining tracked verification manifests are not workspace ownership. Manifest membership is build ownership, not semantic coverage ownership.

The 92-path historical appendix is a literal set preserved from the earlier report; its source revision is `6c21f40807a142bd8d0899fb9b682f1e4c16e15f`. Important provenance limitation: the earlier report did not preserve the exact selector-and-exclusion command that produced “92”, so that historical residual cannot honestly be recomputed from an exclusion algorithm. Do not describe it as the output of the broad selector above. To reproduce the appendix exactly, use the checked-in literal block as the canonical set, sort it bytewise, and verify its paths against `git ls-files` at the pinned revision; the broad selector is a separate inventory. At that revision the broad selector count was 556, versus 622 at printed baseline `9ff2af01407f76338987a72ee2164aadb55d1713` (increase 66). The prior residual count 92 therefore is not comparable to either broad-selector total; no numeric mismatch between residual-generating sets is measurable without the missing historical exclusions. Other selected paths and non-source tracked paths remain outside that appendix and are not thereby excluded from coverage.

The 92 literal entries have these path-by-path mechanical role labels (apply rules in order; any exception must be named): `verification/**/src/*.rs` and `verification/probes/paired-media/*-rust-baseline.rs` or `prior_response_body_limit.rs` are Rust tool/probe/library implementation (8); `.cpp`/`.cc` entries are native adapters, probes, or runners (31); `.sh` entries are harness/reproduction launchers (8); `.py` entries are Python adapters, report/inventory/replay utilities, and fixture-generation/observation-check utilities (45). The Rust paths are exactly the two `enrollment-readback/src` files, the paired-media baseline/probe Rust files, the configured-separator-pair and ordinary-labels/rust-replay `src/main.rs`, and `unit-replay/src/main.rs`; none is under a Rust `tests/` directory. These are source implementations, not test-data files. The Python `make-fixtures.py` is fixture-generation code, not generated output; generated fixture outputs and all test inputs/captured results are data. No generated output is among the 92. For deterministic role assignment within that set, label `crs_offline/**`, `modsecurity-regression/**`, `reference-regression/**`, `unit-inventory/**`, and `unit-replay/**` as verification harness/adapter/replay/report tools; label `probes/**`, `paired-json-fruit/**`, root `native_query_phase.cpp`, and the other `native*/`, `bare-*`, `force-*`, and `method-units/**` paths as native probes/adapters. Label `enrollment-readback/src/**`, `ordinary-labels/src/**`, `rust-replay/src/**`, and `configured-separator-pair/src/**` as Rust comparator/probe implementations. Within those groups, `check*.py`/`check-observations.py` are observation checkers, `make-fixtures.py` is a fixture generator, and `run*.py`, `run.sh`, `reproduce.sh`, and `native_runner.cpp` are harness/launchers. This rule yields a role for each literal path using its directory and basename, without inspecting test inputs. This labels source *role*, not production-runtime status or LLVM membership. Workspace manifest membership (four Rust crates; `configured-separator-pair` standalone) establishes build ownership only.

For a deterministic refresh: at the pinned source SHA materialize the literal appendix paths to a newline-delimited file, byte-sort/unique it, and assert each path occurs in `git ls-files`; then regenerate the broad selector output shown above and compare sets with `comm -3` (these are deliberately different inventories, not a recipe for the historical 92). Enumerate the complete tracked tree separately with `git ls-files`, inspect Cargo manifests and path/location plus source declarations without executing scripts or reading test scenarios, and assign every path one primary role: runtime, maintained verification implementation, test/example/build source, generated output (record generator and input), third-party, or data/evidence/archive. Add overlapping semantic scopes and LLVM-export presence separately. For additions/renames use `git diff --name-status <prior-sha> <sha>` and classify every new path by the same rule; unresolved provenance remains an explicit residual, never an exclusion. At the pinned baseline the selector gives 622; this is not a current full source-universe count because extensions outside the selector require independent enumeration.

For a future report pin exact SHA, `cargo llvm-cov` command/configuration and exporter format, path normalization, instrumentation/language limitations, ledger revision, and classification residual. Refresh membership and anchors whenever source or workspace changes. Keep project-wide totals deduplicated by path and line; do not exclude low coverage. Membership and LLVM executable-line denominator must be reported as separate concepts.

### Checked-in residual path listing (pinned checkout)

The following literal historical residual has 92 entries: 45 `.py`, 30 `.cpp`, one `.cc`, eight `.sh`, and eight `.rs`. Their primary role is maintained verification implementation/harness, not fixture/data, archive or generated output. This role distinction is path-by-path as follows: Python entries are the listed `crs_offline/`, `modsecurity-regression/`, `probes/paired-media/**/check-observations.py` and `make-fixtures.py`, `reference-regression/`, `t1523-unkeyed-names/native/check.py`, and `unit-inventory/` scripts; C/C++ entries are the listed native adapters/probes/runners; shell entries are the listed `run.sh`/`reproduce.sh`; the eight Rust entries are exactly the Rust paths in the list (two `enrollment-readback/src`, two `probes/paired-media`, three `reference-regression/**/src/main.rs`, and `unit-replay/src/main.rs`). The Rust `src/` files are executable tool/probe programs or library code, not tests; `unit-replay/tests/stage_stream.rs`, which is not in this historical 92-path list, is test source and is classified separately by its `tests/` path. Test inputs and captured outputs are data, regardless of adjacent harness code. The four workspace Rust verification crates are `unit-replay`, `reference-regression/rust-replay`, `reference-regression/ordinary-labels`, and `enrollment-readback`; `configured-separator-pair` is standalone. Build manifests show build ownership only. This static path/manifest classification does not read test scenarios or establish LLVM executable lines. Non-source paths (data, archives, manifests, generated outputs) require a distinct inventory class, not silent omission.

```text
verification/bare-id-target/native.cpp
verification/bare-streq-operand/native/native.cpp
verification/bare-streq-operand/native/run.sh
verification/crs_offline/actual_same_load.py
verification/crs_offline/adapter.py
verification/crs_offline/association_trial.py
verification/crs_offline/batch.py
verification/crs_offline/compare_fixed_aggregates.py
verification/crs_offline/engine_stage.py
verification/crs_offline/file_profile_pair_kat.py
verification/crs_offline/fixed_declaration.py
verification/crs_offline/identity_manifest.py
verification/crs_offline/initial_manifest.py
verification/crs_offline/inventory.py
verification/crs_offline/join_ledger.py
verification/crs_offline/native_runner.cpp
verification/crs_offline/paired_report.py
verification/crs_offline/prepared_ingress.py
verification/crs_offline/producer_conversion.py
verification/crs_offline/profile.py
verification/crs_offline/reconcile.py
verification/crs_offline/replay.py
verification/crs_offline/same_load.py
verification/enrollment-readback/src/lib.rs
verification/enrollment-readback/src/main.rs
verification/force-request-body-variable/native_matrix.cpp
verification/method-units/native.cpp
verification/modsecurity-regression/adapt.py
verification/native-enrollment-accounting/probe.cpp
verification/native-enrollment-accounting/test.sh
verification/native-matched-var-name/probe.cpp
verification/native_query_phase.cpp
verification/paired-json-fruit/native.cc
verification/probes/named_phase_native.cpp
verification/probes/paired-media/T-1342-native/check-observations.py
verification/probes/paired-media/T-1342-native/initial-clear/native.cpp
verification/probes/paired-media/T-1342-native/native.cpp
verification/probes/paired-media/T-1342-native/reproduce.sh
verification/probes/paired-media/T-1342-rust-baseline.rs
verification/probes/paired-media/T-1398-native/check-observations.py
verification/probes/paired-media/T-1398-native/make-fixtures.py
verification/probes/paired-media/T-1398-native/native.cpp
verification/probes/paired-media/T-1398-native/original/native.cpp
verification/probes/paired-media/T-1398-native/reproduce.sh
verification/probes/paired-media/T-1433-direct/native.cpp
verification/probes/paired-media/T-1433-direct/reproduce.sh
verification/probes/paired-media/native.cpp
verification/probes/paired-media/prior-response_body_limit.rs
verification/probes/response_content_length.cpp
verification/probes/response_tx_assignment.cpp
verification/reference-regression/act-message-visibility.cpp
verification/reference-regression/configured-separator-pair/native.cpp
verification/reference-regression/configured-separator-pair/reproduce.sh
verification/reference-regression/configured-separator-pair/src/main.rs
verification/reference-regression/flow-001.cpp
verification/reference-regression/header-candidate-count-native.cpp
verification/reference-regression/header-candidate-count-run.sh
verification/reference-regression/inventory_report.py
verification/reference-regression/ip-order-probe.cpp
verification/reference-regression/lifecycle_coverage.py
verification/reference-regression/negated-collection-exact.cpp
verification/reference-regression/negated-collection.cpp
verification/reference-regression/ordinary-labels/native.cpp
verification/reference-regression/ordinary-labels/run_named_pair.py
verification/reference-regression/ordinary-labels/src/main.rs
verification/reference-regression/pcre_match.cpp
verification/reference-regression/rule-member-count-native.cpp
verification/reference-regression/run_batch.py
verification/reference-regression/run_fixture.py
verification/reference-regression/run_rust_batch.py
verification/reference-regression/rust-replay/src/main.rs
verification/reference-regression/smoke.cpp
verification/reference-regression/stage_projection.py
verification/t1523-unkeyed-names/native/check.py
verification/t1523-unkeyed-names/native/native.cpp
verification/t1523-unkeyed-names/native/reproduce.sh
verification/unit-inventory/admit_no_match.py
verification/unit-inventory/admit_string_units.py
verification/unit-inventory/extract.py
verification/unit-inventory/fruit_batch_ledger.py
verification/unit-inventory/fruit_kat.py
verification/unit-inventory/fruit_operator_batch.py
verification/unit-inventory/paired_report.py
verification/unit-inventory/paired_transforms.py
verification/unit-inventory/project_outcomes.py
verification/unit-inventory/reference_runner.cpp
verification/unit-inventory/run_paired_smoke.py
verification/unit-inventory/run_reference.py
verification/unit-inventory/unit_smoke.py
verification/unit-replay/replay.py
verification/unit-replay/replay_transformations.py
verification/unit-replay/src/main.rs
```
