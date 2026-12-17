# Scalar TX `SecRuleUpdateTargetByMsg` increment (T-2224)

## Public counterexample and reconstruction

The source is full PR #938 discussion item #7797428614, read through `next_offset: null`. It reports v3.0.17 accepts `scalar-update-unsupported.conf` at `9a624f131735533602e60ee528c828c48e6fbc0a`, while Rust rejects a ByMsg update matched to scalar TX. The comment also discloses `TX.fruit=Quince`, ByMsg, named `ARGS_GET:addon`, and a successful multiMatch scalar rule. It omits original configuration and complete inputs; the original fixture is unavailable. Files here explicitly reconstruct the disclosed labels; they are not identical unseen source. No private artifact or repository checkout was used to recover it.

Public baseline reports native load acceptance/Rust rejection; seven native transactions are mentioned without individual projections. Designer separately measured a disclosed-label reconstruction on task base `42f2c8a8056f3a69dced3375b68fd8c13b395bfe`; its source/raw evidence is retained in `designer-e77/` from artifact `b287726d-39ef-4fea-b51e-e937ca0dc581` (SHA256 `e19a886e6bf92bd955d06aa6262380f012f6046db9acb8e16c6b131d572e49c4`). That is participating Designer evidence, not independent review.

## Supported boundary and measured omission

Ordinary scalar `TX:name` rules can receive positive literal named ByMsg additions for `ARGS`, `ARGS_GET`, or `ARGS_POST`. The original scalar remains a candidate; additions are evaluated independently with existing built-in String operators/transforms. Original-only, added-only, both, neither, multi-hit, absent/changed labels, metadata, counts control and TX/logdata round-trip are tested. Existing request-variable updates, ById/ByTag argument behavior and argument-original behavior remain in shared target-update tests.

`multiMatch` was measured but excluded. On Designer's earlier exact AFTER `ee77aeabe07b6b1c9d720db7f6c83c806e323f0f`, native emitted original then added target messages (2 for both; 3 for multi-hit), while Rust emitted one added-target message. Evidence/raw output are in `designer-e77/REPORT-AFTER.md` and `designer-e77/raw-*`. Current Rust loader explicitly returns `Unsupported` for scalar-TX target updates with multiMatch; native acceptance of this variant remains a load-acceptance difference, not parity. Header targets, whole collection/count additions, exclusions, patterns, non-String operators and negated predicates are likewise explicitly unsupported, never silently discarded.

## Exact paired reconstruction at checkpoint 5c

Designer report `designer-paired-5c361c2/REPORT.md` (artifact `ad4a19e0-497c-4d82-a3e4-a81d711ce069`, SHA256 `6a04587b04c65775d06952c8e2bf096e70f23e70970593c9605804526f27970b`) used identical no-space-label physical fixtures before (`42f2c8a8056f3a69dced3375b68fd8c13b395bfe`) and after (`5c361c2e76ebc9dcb44ab5af063b9a175c7b71b6`). Native v3.0.17 accepts both rulesets; BEFORE Rust rejects both; AFTER Rust accepts ordinary and explicitly rejects multiMatch. Six of seven ordinary case projections agreed. The observed `both` case had one message on both sides, but plural logdata differed: native `ARGS_GET:added=pear|TX:fruit=pear`, Rust `ARGS_GET:added=pear|ARGS_GET:added=pear`. Raw and normalized records are preserved under `designer-paired-5c361c2/`; this is an actual public message difference.

I fixed that path by retaining the matched original scalar as plural metadata while keeping the added candidate as singular `MATCHED_VAR`. Test `scalar_tx_added_candidate_metadata_round_trips_in_ordered_messages` asserts native's ordered logdata bytes. Current fixture includes TX readback rule 31990.

Participating Designer then paired the exact current physical `rules.conf`/`cases.tsv` at base `42f2c8a8056f3a69dced3375b68fd8c13b395bfe` and corrected checkpoint `10b9f1a7fc8820a646dab89879c9b51a74e55138`, with installed unmodified native v3.0.17. Native accepts; baseline Rust rejects Unsupported; corrected Rust accepts. All seven ordinary ordered message/count/metadata/logdata projections match, including original-only, added-only, both, neither, absent-added duplicate input, multi-hit, changed label and unrelated count control. Both-hit logdata is `ARGS_GET:added=pear|TX:fruit=pear`; subsequent TX readback observes `ARGS_GET:added/pear` on both sides. Native phase return 1 and Rust Continue are recorded as distinct API representations, not claimed textually equal. This is participating author-team evidence, not independent verification; the unchanged multiMatch mismatch was not rerun.

Source-only paired materials were supplied as artifact `7653c28a-8a42-4339-84dd-1a970e4dc510` (SHA256 `17ebb8d6f6a83ecc491ccae38bb328bda2c83b4e9c629f2da04d3b475043884e`), including shared inputs, clients, versions, raw results, normalized assertions and reproduction report. The artifact is currently inaccessible to this workspace's artifact download tool; therefore those new materials are not yet vendored here. Designer reports sourcing exact current checkpoint files after the previous artifact was unavailable; physical inode continuity is not claimed. The locally retained `rust-after-10b9f1a.txt` is raw ordered Rust output at that exact checkpoint.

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

At `10b9f1a7fc8820a646dab89879c9b51a74e55138`: locked workspace build with `RUSTFLAGS='-D warnings'`, target_update (45), multi_match (15), modsec lib (281), locked workspace tests, all-target workspace Clippy with `-D warnings`, and nightly fmt check passed. Paired native evidence above is Designer-conducted, not independent.

## Follow-up integrated observation #7801011894 / regression

The newer public comment is in PR #1086, discussion item #7801011894. I read all five discussion entries (`next_offset: null`) and used the full comment body. It provides the exact fenced `minimal.conf` reproduced in `minimal.conf` here; SHA-256 is `dbd53e62e4bcaa7233bb9b87cdc433f28e5a3deae7783a32ffad31b9e9ab1177`. The public input is POST `/basket?vine=guava`, form `crate=lychee`, also retained as `minimal-input.txt` (SHA-256 `4026e9bcc5b3e9d27e90d5e00d4e8f00188a4de55a9b64f043e0f9af734b9785`). Hash verifies the checked-in bytes against the public fenced configuration; the public comment supplies no hash or historical fixture bytes, so no historical byte identity is claimed. The stated actual result is ordered IDs `[426611, 426612]`, with rule 426612 logdata Rust `1`, native v3.0.17 `2`.

The permanent shared-binary test `scalar_tx_message_addition_replays_ordinary_tx_effects_per_match` loads the physical public rule file and supplies the same URI/query and form fields through the Rust public API. It asserts one ordered target-rule message, the following TX readback, fresh-transaction isolation, and phase-4 TX readback in a separate benign response-body witness. The test adds no syntax and uses no `multiMatch`; phase-4 witness is not part of the public minimal file. Native BEFORE/AFTER paired measurements belong to participating Designer `agent-5378`; see the exact-checkpoint report/observations they supply. No independent evidence is claimed here.

The full source-only BEFORE/AFTER package is checked in under `paired-author-evidence/` (Designer artifact `4b3a473c-8848-4ebe-8545-156101f84db0`, SHA-256 `5f342dd01c41789af5af43759c05b689304fdd437d2d79c920fb6081ee47b764`). It includes public clients compiled from source, shared physical fixtures/inputs, raw ordered output, normalized projections, assertion results, commands, allowlisted versions and endpoint provenance. At exact task fork `3d5f6235fc27a3581554381b17b7be4092e966eb`, 93/112 projections agreed and 19 differed; at production checkpoint `e98d410e0a13078040bb23dd505b52bfee15a793`, 112/112 agreed and 0 differed, with 43/43 observation assertions. These are participating-author measurements, not independent verification. A runtime restart discarded the former temporary files; exact archived bytes were restored and hash-checked, both final clients used the same restored physical inputs, and the recompiled native output matched its prior raw output byte-for-byte. Cross-turn inode continuity is not claimed. Unspecified public host details and unavailable historical fixture bytes are disclosed in `paired-author-evidence/README.md` and `AFTER.md`.

The implementation change is limited to `crates/modsec/src/evaluate.rs`: successful scalar-TX target contexts are retained for the existing ordinary TX action scheduler, which replays ordinary TX setvar action segments per successful candidate. Candidate contexts preserve one retained rule message and existing singular/plural projections. This new code uses safe Rust and invokes no project-authored unsafe or FFI directly. Its path uses the existing safe request-argument resolver and transaction state. No changed unsafe object or dependency was identified; there is no new indirect unsafe boundary in this edit. No §6.4 Safety claim is made for unrelated repository unsafe code.

This is limited to scalar TX ordinary String matching and successful named ARGS effects. It does not expand support to regex/capture, multiMatch, or unsupported forms. Only isolated fruit-label pass/log examples are used.
