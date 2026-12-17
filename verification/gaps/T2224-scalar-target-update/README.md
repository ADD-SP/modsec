# Scalar TX `SecRuleUpdateTargetByMsg` increment (T-2224)

## Public counterexample and reconstruction

The cited source is full PR #938 discussion item **#7797428614**, read through `next_offset: null`. It reports v3.0.17 accepts `scalar-update-unsupported.conf` at endpoint `9a624f131735533602e60ee528c828c48e6fbc0a`, while Rust rejects a ByMsg update on a scalar TX target. It also discloses `TX.fruit=Quince`, ByMsg and named `ARGS_GET:addon` labels, and a successful multiMatch scalar rule. The public body does not contain the original config or complete inputs. The original fixture was unavailable; `rules.conf`/`cases.tsv` are an explicit reconstruction, not identical unseen source. No private artifact or repository checkout was used to recover it.

The cited baseline reports native load acceptance and Rust load rejection; seven native transactions are noted without per-transaction output. The Designer independently measured a separate disclosed-label reconstruction on task base `42f2c8a8056f3a69dced3375b68fd8c13b395bfe` and v3.0.17 (source-only evidence artifact below): native accepted 13/13 configs, Rust 6/13, and all 48 jointly executable message projections agreed. This result is Designer evidence, not independent review, and uses the exact inputs listed in `designer-e77/`, not the newer shared files in this directory.

## Implemented boundary and explicit omission

For an ordinary scalar `TX:name` rule, ByMsg can append positive literal named `ARGS`, `ARGS_GET`, or `ARGS_POST` selectors. The TX scalar remains a candidate; added values are evaluated independently with existing built-in String operators and transformations. Original-only, added-only, both, neither, multiple physical hits, absent/changed message labels, metadata and ordered logdata are covered. Existing request-variable updates, ById/ByTag argument behavior, and argument-original behavior remain covered by the shared test binary.

`multiMatch` was measured and **excluded**: on Designer evidence endpoint `ee77aeabe07b6b1c9d720db7f6c83c806e323f0f`, the native emits original then added candidate messages (2 for both; 3 for multi-hit), while Rust emitted only the added message (1 in each case). The exact evidence and limits are in `designer-e77/REPORT-AFTER.md`, `raw-native/`, and `raw-after/`; artifact `b287726d-39ef-4fea-b51e-e937ca0dc581`, SHA-256 `e19a886e6bf92bd955d06aa6262380f012f6046db9acb8e16c6b131d572e49c4`. The current compiler explicitly rejects multiMatch with scalar-TX target updates rather than accepting incorrect multiplicity. Native acceptance of that variant remains a known load-acceptance difference, not claimed as parity.

Header targets, whole collections/counts as additions, exclusions, pattern selectors, non-String operators, and negated predicates likewise remain explicitly unsupported for scalar-TX updates. They produce structured `Unsupported` errors. No syntax is silently discarded. Count rules themselves remain unrelated controls.

## Shared files and commands

`rules.conf` + `cases.tsv` and `multimatch.conf` + `multimatch-cases.tsv` are the physical files consumed by both public clients; raw observations must retain the actual endpoint and file hashes. They include disclosed no-space `quince-ledger`, `orchard-target`, `orchard-v1`, revision `7` labels. The Rust client records load results and ordered messages; the C++ source uses the installed unmodified public v3.0.17 API.

```sh
cargo run --locked -p modsec --example scalar_target_measure -- verification/gaps/T2224-scalar-target-update
pkg-config --modversion modsecurity
g++ -std=c++17 verification/gaps/T2224-scalar-target-update/native_measure.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/t2224-native
/tmp/t2224-native verification/gaps/T2224-scalar-target-update
```

`versions.txt` records Rust/Cargo, pkg-config v3.0.17, C++ compiler and official archive checksum. `rust-after-5c361c2.txt` is raw Rust-only output at checkpoint `5c361c2e76ebc9dcb44ab5af063b9a175c7b71b6`. A Designer paired run of these exact physical files at base and this checkpoint was requested after the earlier spaced-label native rejection; it is not yet claimed.

## Rust result at `5c361c2e76ebc9dcb44ab5af063b9a175c7b71b6`

`rules.conf` loads; `original-only`, `added-only`, `both`, `multiple-added`, and `absent-added` emit one message (31982), `neither` emits none. Added-only/both logdata is `ARGS_GET:added=pear|ARGS_GET:added=pear`; original-only/absent-addition is `TX:fruit=pear|TX:fruit=pear`. Tag/version/revision are `orchard-target`/`orchard-v1`/`7`. The two-added-value `count-control` case emits only unrelated rule 31989 with `ARGS_GET:added=2`; the scalar update rule misses. `multimatch.conf` returns `Unsupported` with `multiMatch with scalar TX target updates is unsupported`; no Rust transaction is claimed for it. Full byte-vector output is `rust-after-5c361c2.txt`.

These finite benign fixtures do not establish general operator parity, chains, patterns, exclusions, selector counts, header/response targets, security behavior or universal compatibility.

## §6.4 impact inventory

Production changes: `compile.rs` records supported additions on `RuleCondition::TxValue`; `evaluate.rs` resolves named ARGS candidates and evaluates existing String operators/transforms; `lib.rs` stores the update list. The indirect runtime call is safe `RequestVariables::try_resolve` for ARGS. No project-authored unsafe function/block/impl, C ABI or native object is added, modified, or reached by this restricted String/ARGS path. Detector FFI and production libmodsecurity are outside the accepted scope. Dependencies and Cargo.lock are unchanged.

## Checks

At exact checkpoint `5c361c2e76ebc9dcb44ab5af063b9a175c7b71b6`: targeted `target_update` 44 passed, `multi_match` 15 passed, and `modsec --lib` 281 passed; locked `RUSTFLAGS='-D warnings'` workspace build, `cargo test --workspace --locked`, all-target Clippy with `-D warnings`, and nightly workspace fmt passed. The native client source compiled against pkg-config v3.0.17; paired native results for the current physical fixture remain pending.
