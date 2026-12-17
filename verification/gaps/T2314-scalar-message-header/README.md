# Scalar TX message-selected request-header target gap

Status: implementation checkpointed; paired Designer AFTER evidence for production checkpoint `e9b25847e0df39ad12a125cb754cdf0c10dde01a` is in progress. Keep issue open until that evidence is recorded and reviewed.

This record addresses only a single positive literal `REQUEST_HEADERS:name` addition selected by `SecRuleUpdateTargetByMsg` on supported scalar `TX:name` rules, including bare and quoted target forms. It does not claim ByTag, RESOURCE, POST, pattern, chain, or full directive compatibility.

## Source basis and reconstructed inputs

`before/REPORT.md` documents public discussion-body provenance and hashes, reconstruction limits, the actual assignment-base endpoint, environment/build commands, raw observations, and omitted scope. The public reports stated bounded observations but did not provide exact complete historical configuration bytes; the reconstruction is explicitly not asserted to be that historical input. The cited #1094 ordering counterexample is excluded as unrelated.

The source-only reproducibility harness, shared fixture files, ordered inputs, raw observations, normalization, and public discussion excerpts are preserved here. Artifact received from participating Designer: `c0bf75b2-8ecd-4931-951a-ba77ffa22155`, SHA-256 `f473e96fdab81bb77204af813e46ef92b3fb57727cb48aaa9050230f7a07f289` (archive); extracted files retain individual raw data. It contains no executable binary.

## Implementation and regression

On the assignment base `c41bda30222d195c86e58476e6587fd3bf2c23b8`, the scalar-TX lowering constrained updates to named argument families. The implementation adds `REQUEST_HEADERS` to that scalar-only family check; positive one-selector, non-pattern validation and existing typed errors remain. Existing ordinary request-variable update handling is unchanged. The shared `crates/modsec/tests/target_update.rs` binary now tests added-only/missing/nonmatching cases, repeated header order, actual label case, exact message selection, retained TX action visibility and subsequent TX rule, and original-only behavior. Existing tests continue covering ordinary target families and typed unsupported/error forms.

No `unsafe` code or bridge was edited. The changed compiler path lowers the literal into the existing scalar `updated_targets` list; its execution reaches existing transaction/header resolution code in `evaluate.rs` and `state.rs`/`RequestVariables`. This is an indirect effect on the existing request-header bridge, which is implemented in safe Rust in these paths; no project-authored unsafe object in the changed call path was identified. No §6.4 Safety evidence is claimed or substituted by routine tests.

## Local verification

At production checkpoint `e9b25847e0df39ad12a125cb754cdf0c10dde01a`:

- `cargo test -p modsec --test target_update --locked`: 53 passed.
- `cargo test -p modsec --lib --locked`: 285 passed.

At documentation checkpoint `687f75347b4bb7a9676c723808ebe8062d6bc24e` (same production code):

- `RUSTFLAGS='-D warnings' cargo build --workspace --locked`: passed.
- `cargo test --workspace --locked`: passed, including doctests.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: passed.
- `cargo +nightly fmt --all -- --check`: passed.

These are author self-tests, not independent review, safety review, or proof of complete compatibility. Paired AFTER data will be appended without relabeling the BEFORE endpoint.
