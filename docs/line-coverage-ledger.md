# Unexcluded line-coverage source ledger

This declarative ledger describes how to interpret an integrated `cargo llvm-cov` unexcluded line export; it is not a coverage result, line count, threshold claim, complete accounting or acceptance. Source inventory was run at PR source checkout `6c21f40807a142bd8d0899fb9b682f1e4c16e15f` (the source tree investigated; documentation-only changes do not affect these declarations). Re-run and refresh on source/workspace changes.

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

Recorded run at `6c21f40807a142bd8d0899fb9b682f1e4c16e15f`: `git ls-files` selector produced 556 paths; 201 under `crates/`, 354 under `verification/`, and one root `Cargo.toml`; the `crates/modsec/src` listing contained 28 modules, including `clock.rs`, `detector.rs`, `extension.rs`, `lib.rs`, `process_clock.rs`, and `source_map.rs`. The Rust declaration search in that directory produced 517 matching declarations. The vendor/evidence/probes/gaps selector found 246 paths (including vendor, evidence, probe and gap trees). `verification/` had 2,583 tracked paths; top-level classes include maintained tool trees, tests, evidence/gaps (1,742 gap files and 412 evidence files), fixtures and archives. These are raw command results, not coverage counts.

The path classes stated above account for the observed root/crates/verification selector locations. **Unclassified semantic roles remain:** all 556 selected paths have not undergone exhaustive per-file purpose review; in particular mixed verification subtrees and generated-source provenance need path-by-path confirmation. The exact source-selector residual is now listed in “Checked-in residual path listing” below; it contains 92 explicitly `UNCLASSIFIED` paths. This does not resolve non-source tracked paths, generated/vendor provenance elsewhere, or semantic classification of other selector paths. Do not claim an empty residual. Before a measured report, classify these paths and enumerate other residuals or verify an empty residual after review. `git ls-files` also includes source-like extensions not captured by this selector; enumerate them separately when defining the export universe. Confirm workspace members from manifests, inspect tracked examples/tests/build scripts, and attach function/range anchors with `nl -ba`; do not execute repository scripts as an inventory shortcut.

For a future report pin exact SHA, `cargo llvm-cov` command/configuration and exporter format, path normalization, instrumentation/language limitations, ledger revision, and classification residual. Refresh membership and anchors whenever source or workspace changes. Keep project-wide totals deduplicated by path and line; do not exclude low coverage. Membership and LLVM executable-line denominator must be reported as separate concepts.

### Checked-in residual path listing (pinned checkout)

The following is the literal residual from the repeatable tracked-source selector, restricted to `verification/`, after removing paths clearly named as evidence/gaps/fixtures/archive/tests and `test_*.py`. Each is explicitly `UNCLASSIFIED` as to maintained-tool vs test/probe/evidence role (not omitted); inspect and classify before any coverage claim. This is a path inventory, not a finding that every file contributes executable LLVM lines. Reproduce with the selector above plus the same exclusions. Non-source verification paths not in that selector (including data, archives and manifests) remain membership candidates and must be reviewed separately; this residual list does not purport to enumerate them.

```text
UNCLASSIFIED verification/bare-id-target/native.cpp
UNCLASSIFIED verification/bare-streq-operand/native/native.cpp
UNCLASSIFIED verification/bare-streq-operand/native/run.sh
UNCLASSIFIED verification/crs_offline/actual_same_load.py
UNCLASSIFIED verification/crs_offline/adapter.py
UNCLASSIFIED verification/crs_offline/association_trial.py
UNCLASSIFIED verification/crs_offline/batch.py
UNCLASSIFIED verification/crs_offline/compare_fixed_aggregates.py
UNCLASSIFIED verification/crs_offline/engine_stage.py
UNCLASSIFIED verification/crs_offline/file_profile_pair_kat.py
UNCLASSIFIED verification/crs_offline/fixed_declaration.py
UNCLASSIFIED verification/crs_offline/identity_manifest.py
UNCLASSIFIED verification/crs_offline/initial_manifest.py
UNCLASSIFIED verification/crs_offline/inventory.py
UNCLASSIFIED verification/crs_offline/join_ledger.py
UNCLASSIFIED verification/crs_offline/native_runner.cpp
UNCLASSIFIED verification/crs_offline/paired_report.py
UNCLASSIFIED verification/crs_offline/prepared_ingress.py
UNCLASSIFIED verification/crs_offline/producer_conversion.py
UNCLASSIFIED verification/crs_offline/profile.py
UNCLASSIFIED verification/crs_offline/reconcile.py
UNCLASSIFIED verification/crs_offline/replay.py
UNCLASSIFIED verification/crs_offline/same_load.py
UNCLASSIFIED verification/enrollment-readback/src/lib.rs
UNCLASSIFIED verification/enrollment-readback/src/main.rs
UNCLASSIFIED verification/force-request-body-variable/native_matrix.cpp
UNCLASSIFIED verification/method-units/native.cpp
UNCLASSIFIED verification/modsecurity-regression/adapt.py
UNCLASSIFIED verification/native-enrollment-accounting/probe.cpp
UNCLASSIFIED verification/native-enrollment-accounting/test.sh
UNCLASSIFIED verification/native-matched-var-name/probe.cpp
UNCLASSIFIED verification/native_query_phase.cpp
UNCLASSIFIED verification/paired-json-fruit/native.cc
UNCLASSIFIED verification/probes/named_phase_native.cpp
UNCLASSIFIED verification/probes/paired-media/T-1342-native/check-observations.py
UNCLASSIFIED verification/probes/paired-media/T-1342-native/initial-clear/native.cpp
UNCLASSIFIED verification/probes/paired-media/T-1342-native/native.cpp
UNCLASSIFIED verification/probes/paired-media/T-1342-native/reproduce.sh
UNCLASSIFIED verification/probes/paired-media/T-1342-rust-baseline.rs
UNCLASSIFIED verification/probes/paired-media/T-1398-native/check-observations.py
UNCLASSIFIED verification/probes/paired-media/T-1398-native/make-fixtures.py
UNCLASSIFIED verification/probes/paired-media/T-1398-native/native.cpp
UNCLASSIFIED verification/probes/paired-media/T-1398-native/original/native.cpp
UNCLASSIFIED verification/probes/paired-media/T-1398-native/reproduce.sh
UNCLASSIFIED verification/probes/paired-media/T-1433-direct/native.cpp
UNCLASSIFIED verification/probes/paired-media/T-1433-direct/reproduce.sh
UNCLASSIFIED verification/probes/paired-media/native.cpp
UNCLASSIFIED verification/probes/paired-media/prior-response_body_limit.rs
UNCLASSIFIED verification/probes/response_content_length.cpp
UNCLASSIFIED verification/probes/response_tx_assignment.cpp
UNCLASSIFIED verification/reference-regression/act-message-visibility.cpp
UNCLASSIFIED verification/reference-regression/configured-separator-pair/native.cpp
UNCLASSIFIED verification/reference-regression/configured-separator-pair/reproduce.sh
UNCLASSIFIED verification/reference-regression/configured-separator-pair/src/main.rs
UNCLASSIFIED verification/reference-regression/flow-001.cpp
UNCLASSIFIED verification/reference-regression/header-candidate-count-native.cpp
UNCLASSIFIED verification/reference-regression/header-candidate-count-run.sh
UNCLASSIFIED verification/reference-regression/inventory_report.py
UNCLASSIFIED verification/reference-regression/ip-order-probe.cpp
UNCLASSIFIED verification/reference-regression/lifecycle_coverage.py
UNCLASSIFIED verification/reference-regression/negated-collection-exact.cpp
UNCLASSIFIED verification/reference-regression/negated-collection.cpp
UNCLASSIFIED verification/reference-regression/ordinary-labels/native.cpp
UNCLASSIFIED verification/reference-regression/ordinary-labels/run_named_pair.py
UNCLASSIFIED verification/reference-regression/ordinary-labels/src/main.rs
UNCLASSIFIED verification/reference-regression/pcre_match.cpp
UNCLASSIFIED verification/reference-regression/rule-member-count-native.cpp
UNCLASSIFIED verification/reference-regression/run_batch.py
UNCLASSIFIED verification/reference-regression/run_fixture.py
UNCLASSIFIED verification/reference-regression/run_rust_batch.py
UNCLASSIFIED verification/reference-regression/rust-replay/src/main.rs
UNCLASSIFIED verification/reference-regression/smoke.cpp
UNCLASSIFIED verification/reference-regression/stage_projection.py
UNCLASSIFIED verification/t1523-unkeyed-names/native/check.py
UNCLASSIFIED verification/t1523-unkeyed-names/native/native.cpp
UNCLASSIFIED verification/t1523-unkeyed-names/native/reproduce.sh
UNCLASSIFIED verification/unit-inventory/admit_no_match.py
UNCLASSIFIED verification/unit-inventory/admit_string_units.py
UNCLASSIFIED verification/unit-inventory/extract.py
UNCLASSIFIED verification/unit-inventory/fruit_batch_ledger.py
UNCLASSIFIED verification/unit-inventory/fruit_kat.py
UNCLASSIFIED verification/unit-inventory/fruit_operator_batch.py
UNCLASSIFIED verification/unit-inventory/paired_report.py
UNCLASSIFIED verification/unit-inventory/paired_transforms.py
UNCLASSIFIED verification/unit-inventory/project_outcomes.py
UNCLASSIFIED verification/unit-inventory/reference_runner.cpp
UNCLASSIFIED verification/unit-inventory/run_paired_smoke.py
UNCLASSIFIED verification/unit-inventory/run_reference.py
UNCLASSIFIED verification/unit-inventory/unit_smoke.py
UNCLASSIFIED verification/unit-replay/replay.py
UNCLASSIFIED verification/unit-replay/replay_transformations.py
UNCLASSIFIED verification/unit-replay/src/main.rs
```
