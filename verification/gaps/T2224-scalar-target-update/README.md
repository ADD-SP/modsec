# Scalar TX `SecRuleUpdateTargetByMsg` increment (T-2224)

## Public source and reconstruction

The public source is PR #938 discussion item **#7797428614**, read in full through the last `read_discussion` page (`next_offset: null`). It reports that on endpoint `9a624f131735533602e60ee528c828c48e6fbc0a`, unmodified v3.0.17 accepts `scalar-update-unsupported.conf` while Rust rejects a ByMsg update matched to a scalar TX rule (`message target update matched a rule with unsupported target form`). The comment also notes a successful scalar `TX.fruit=Quince` multiMatch rule. The public comment does not include the original config or complete inputs. The original fixture was unavailable; the committed files are an explicit reconstruction from the disclosed TX/ByMsg/named-argument labels, not identical unseen source. No private artifact or repository checkout was used to recover it.

The cited baseline says native loads and Rust rejects; seven native transactions are reported but their individual projections are not printed. Rust has no transaction outputs because its load failed. This historical report is distinct from task baseline `42f2c8a8056f3a69dced3375b68fd8c13b395bfe`. Designer paired BEFORE/AFTER observations for this reconstruction are pending and must be bound to exact endpoints.

## Implemented boundary

For an ordinary scalar `TX:name` rule, a matching ByMsg update may append positive literal named `ARGS`, `ARGS_GET`, or `ARGS_POST` selectors. Original TX remains a candidate; added arguments are independent candidates using existing built-in String operators and transformations. `multiMatch` is included only on this measured String path; rounds replay without writing transformed bytes back into TX. Message metadata and ordered logdata remain associated with the selected candidate; one match emits one message.

Header targets, whole collections/counts, exclusions, pattern selectors, non-String operators, and negated predicates remain unsupported for scalar-TX updates and return structured `Unsupported` errors. No syntax is silently discarded. Existing request-variable target updates, ById/ByTag argument behavior, and argument-original behavior remain covered by the shared `target_update` test binary.

## Shared fixtures and commands

`rules.conf` + `cases.tsv`, and `multimatch.conf` + `multimatch-cases.tsv`, are physical files consumed by both clients. Cases cover original-only, added-only, both, neither, repeated hits and absent addition; metadata includes message, tag, version, revision and ordered logdata. Other permanent cases cover changed/absent labels, unsupported forms and count controls.

From repository root:

```sh
cargo run --locked -p modsec --example scalar_target_measure -- verification/gaps/T2224-scalar-target-update
pkg-config --modversion modsecurity
g++ -std=c++17 verification/gaps/T2224-scalar-target-update/native_measure.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/t2224-native
/tmp/t2224-native verification/gaps/T2224-scalar-target-update
```

The paired report must retain endpoint SHAs, commands, source/config identity, versions, load results, ordered case/message rows and raw output. `versions.txt` lists Rust/Cargo, installed modsecurity/pkg-config, C++ compiler and official archive checksum; no environment dump or credentials. `rust-after-51e365b.txt` is Rust-only output at checkpoint `51e365b67a81d45449d39f7fd17e12071d699416`, not a native differential. `rust-after-e97dc2bd.txt` is an earlier superseded Rust-only run.

## Rust observations at `51e365b67a81d45449d39f7fd17e12071d699416`

Both rulesets load and all stages return Continue. Ordinary cases `original-only`, `added-only`, `both`, `multiple-added`, and `absent-added` emit one message (31982); `neither` emits none. Added-only/both logdata is `ARGS_GET:added=pear|ARGS_GET:added=pear`; original-only/absent-addition is `TX:fruit=pear|TX:fruit=pear`. Tag/version/revision are `fruit-tag`/`fruit-v1`/`7`. MultiMatch original-only, added-only, and both emit one message (31988), with matched value `quince` and selected name `TX:fruit` or `ARGS_GET:added`; neither emits none. Raw byte-vector output is in `rust-after-51e365b.txt`.

These finite benign examples do not establish general operator parity, chains, patterns, exclusions, selector counts, response/header targets, security behavior, or universal compatibility. Count selectors are only an unrelated preservation control.

## §6.4 impact inventory

Production changes are in `compile.rs` (store additions on `RuleCondition::TxValue`), `evaluate.rs` (resolve/evaluate named ARGS candidates with existing String operators/transforms), and `lib.rs` (store additions). The indirect runtime call is existing safe `RequestVariables::try_resolve` for ARGS. No project-authored unsafe function/block/impl, C ABI, or native object is added, modified, or reached by this restricted String/ARGS path. `detectSQLi`/`detectXSS`, FFI and production libmodsecurity are outside the supported operator scope. Dependencies and Cargo.lock are unchanged.

## Checks

At `51e365b67a81d45449d39f7fd17e12071d699416`: targeted `target_update` 44 passed, `multi_match` 15 passed, `modsec --lib` 281 passed; locked workspace build with `RUSTFLAGS='-D warnings'`, `cargo test --workspace --locked`, all-target workspace Clippy with `-D warnings`, and nightly workspace fmt passed. Native client source compiled against installed pkg-config v3.0.17. No native measurement is claimed until the paired Designer report is appended.
