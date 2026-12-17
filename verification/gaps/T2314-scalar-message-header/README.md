# Scalar TX message-selected request-header target gap

Status: implementation checkpointed; participating Designer AFTER evidence is preserved, not independent verification. The gap remains open pending independent review/verification and any required follow-up.

This record addresses only a single positive literal `REQUEST_HEADERS:name` addition selected by `SecRuleUpdateTargetByMsg` on supported scalar `TX:name` rules, including bare and quoted target forms. It does not claim ByTag, RESOURCE, POST, pattern, chain, or full directive compatibility.

## Source basis and reconstructed inputs

`before/REPORT.md` documents public discussion-body provenance and hashes, reconstruction limits, the actual assignment-base endpoint, environment/build commands, raw observations, and omitted scope. The public reports stated bounded observations but did not provide exact complete historical configuration bytes; the reconstruction is explicitly not asserted to be that historical input. The cited #1094 ordering counterexample is excluded as unrelated.

The source-only reproducibility harness, shared fixture files, ordered inputs, raw observations, normalization, and public discussion excerpts are preserved here. BEFORE artifact `c0bf75b2-8ecd-4931-951a-ba77ffa22155`, SHA-256 `f473e96fdab81bb77204af813e46ef92b3fb57727cb48aaa9050230f7a07f289`; combined BEFORE/AFTER artifact `036b7212-70a7-4e22-b1b4-7d2f52215a7a`, SHA-256 `1760f5bf1ba0aba2d9e4b070768f5a78ec1f2e8746734ec12a66b49972bec460`. Extracted files retain raw data, with source-only artifacts and no executable binaries.

## Participating Designer AFTER result

At production checkpoint `e9b25847e0df39ad12a125cb754cdf0c10dde01a`, the paired report in `AFTER.md` records native acceptance 8/8 and Rust acceptance 8/8; 440/440 ordered message snapshots equal; 940 finite behavior-characterization assertions passed. BEFORE Rust accepted 4/8 and rejected the four exact-selector header additions as typed Unsupported. The report discloses that turn reset removed original scratch files: byte-identical fixtures were restored from the verified BEFORE artifact, hashes checked, and both freshly built clients read the same restored physical files. It does not claim cross-turn inode continuity. This is participating author-team evidence, not independent review, Safety evidence or acceptance.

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
