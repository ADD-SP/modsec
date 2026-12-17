# Scalar TX `SecRuleUpdateTargetByMsg` increment (T-2224)

## Public counterexample and reconstruction

The source is full PR #938 discussion item #7797428614, read through `next_offset: null`. It reports v3.0.17 accepts `scalar-update-unsupported.conf` at `9a624f131735533602e60ee528c828c48e6fbc0a`, while Rust rejects a ByMsg update matched to scalar TX. The comment also discloses `TX.fruit=Quince`, ByMsg, named `ARGS_GET:addon`, and a successful multiMatch scalar rule. It omits original configuration and complete inputs; the original fixture is unavailable. Files here explicitly reconstruct the disclosed labels; they are not identical unseen source. No private artifact or repository checkout was used to recover it.

Public baseline reports native load acceptance/Rust rejection; seven native transactions are mentioned without individual projections. Designer separately measured a disclosed-label reconstruction on task base `42f2c8a8056f3a69dced3375b68fd8c13b395bfe`; its source/raw evidence is retained in `designer-e77/` from artifact `b287726d-39ef-4fea-b51e-e937ca0dc581` (SHA256 `e19a886e6bf92bd955d06aa6262380f012f6046db9acb8e16c6b131d572e49c4`). That is participating Designer evidence, not independent review.

## Supported boundary and measured omission

Ordinary scalar `TX:name` rules can receive positive literal named ByMsg additions for `ARGS`, `ARGS_GET`, or `ARGS_POST`. The original scalar remains a candidate; additions are evaluated independently with existing built-in String operators/transforms. Original-only, added-only, both, neither, multi-hit, absent/changed labels, metadata, counts control and TX/logdata round-trip are tested. Existing request-variable updates, ById/ByTag argument behavior and argument-original behavior remain in shared target-update tests.

`multiMatch` was measured but excluded. On Designer's earlier exact AFTER `ee77aeabe07b6b1c9d720db7f6c83c806e323f0f`, native emitted original then added target messages (2 for both; 3 for multi-hit), while Rust emitted one added-target message. Evidence/raw output are in `designer-e77/REPORT-AFTER.md` and `designer-e77/raw-*`. Current Rust loader explicitly returns `Unsupported` for scalar-TX target updates with multiMatch; native acceptance of this variant remains a load-acceptance difference, not parity. Header targets, whole collection/count additions, exclusions, patterns, non-String operators and negated predicates are likewise explicitly unsupported, never silently discarded.

## Exact paired reconstruction at checkpoint 5c

Designer report `designer-paired-5c361c2/REPORT.md` (artifact `ad4a19e0-497c-4d82-a3e4-a81d711ce069`, SHA256 `6a04587b04c65775d06952c8e2bf096e70f23e70970593c9605804526f27970b`) used identical no-space-label physical fixtures before (`42f2c8a8056f3a69dced3375b68fd8c13b395bfe`) and after (`5c361c2e76ebc9dcb44ab5af063b9a175c7b71b6`). Native v3.0.17 accepts both rulesets; BEFORE Rust rejects both; AFTER Rust accepts ordinary and explicitly rejects multiMatch. Six of seven ordinary case projections agreed. The observed `both` case had one message on both sides, but plural logdata differed: native `ARGS_GET:added=pear|TX:fruit=pear`, Rust `ARGS_GET:added=pear|ARGS_GET:added=pear`. Raw and normalized records are preserved under `designer-paired-5c361c2/`; this is an actual public message difference.

I fixed that path by retaining the matched original scalar as plural metadata while keeping the added candidate as singular `MATCHED_VAR`. Test `scalar_tx_added_candidate_metadata_round_trips_in_ordered_messages` asserts native's ordered logdata bytes. The separate current fixture includes subsequent TX readback rule 31990; it was added after the 5c paired run, so no native TX-readback result is claimed yet. A new paired run is needed at the corrected checkpoint.

## Fixtures and reproduction

`rules.conf`/`cases.tsv` and `multimatch.conf`/`multimatch-cases.tsv` are shared physical files. The ordinary fixture includes `quince-ledger`, `orchard-target`, `orchard-v1`, revision 7, count control, and TX metadata readback. Rust source client prints ordered messages; C++ source uses installed unmodified v3.0.17 public API.

```sh
cargo run --locked -p modsec --example scalar_target_measure -- verification/gaps/T2224-scalar-target-update
pkg-config --modversion modsecurity
g++ -std=c++17 verification/gaps/T2224-scalar-target-update/native_measure.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/t2224-native
/tmp/t2224-native verification/gaps/T2224-scalar-target-update
```

`rust-after-8378c884.txt` is raw Rust output before the plural metadata fix, checkpoint `8378c884edd28e71f58bdd5e943d46a8fd430757`; not a native differential. `versions.txt` records Rust/Cargo, pkg-config v3.0.17, C++ compiler and official source archive checksum. No environment dump/credentials.

## §6.4 impact

Production changes are in `compile.rs` (supported additions on `RuleCondition::TxValue`), `evaluate.rs` (resolve/evaluate named ARGS and preserve original-vs-added match context), and `lib.rs` (store additions). The new path uses safe Rust `RequestVariables::try_resolve`; target-update plural metadata is selected directly from the scalar TX context or added fallback and does not reach collection-index FFI. No project-authored unsafe function/block/impl, C ABI, native object, dependency or lockfile was added/modified. Existing unrelated collection-index and detector FFI are not reached by this restricted String/ARGS path. Production libmodsecurity is not used.

## Checks

At `8378c884edd28e71f58bdd5e943d46a8fd430757`, before the plural fix: target_update 45, multi_match 15, modsec lib 281, and workspace tests passed; all-target workspace Clippy `RUSTFLAGS='-D warnings'` and nightly fmt passed. Locked workspace build with `-D warnings` passed at `5c361c2e76ebc9dcb44ab5af063b9a175c7b71b6`; production Rust sources were unchanged at 8378. After the plural fix, the focused regression and `target_update` (45) pass locally; workspace build/tests, Clippy/fmt and exact-head native pairing must be rerun at its checkpoint.
