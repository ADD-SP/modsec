# T-2657 author evidence: original query-pattern metadata

This is participating implementer evidence, not independent verification or safety clearance.

## Scope and revisions

Base: `ce2ace480e65aad1dc8fee13a05b2c7f72cf98b9`. First focused fix commit: `79ea61cb209125a1166192d2f5b1aeed90c99ee4`, persisted as `e9163eb2d7344bc33d1b9ca59459a594034f439e`. Production `evaluate.rs` SHA-256 after the fix: `b96b03e018b9b94ba605b999f58805c59cd28f02514eb56702299a6b358bdd32`. Later changes add regressions/evidence and move the temporary probe source here; they do not change production behavior. The PR records the exact final head.

The original clients, three altered fixtures and input TSV are copied unchanged from `T2202-BYMSG-PATTERN-ORIGINAL-001/after-242a53a/`. The three target fixtures are also retained and rerun after the fix. `boundary.conf`/`.tsv` are fresh ordinary inert controls, using a different selector, value, IDs, decoded query key and nonmatching neighbor. Both clients read the identical files in each paired run. All activity uses local public API calls and synthetic ordinary requests; no traffic, detector tests, instrumentation or production dependency changes.

## Observations

- Before: original altered-addition produces native `ARGS_GET:crate_37|PAPAYA` versus Rust `ARGS_GET:/^crate_/|PAPAYA`; later TX witness differs accordingly. Fresh boundary original-only produces native `ARGS_GET:box_7|ARGS_GET:box_7|GUAVA|GUAVA` versus Rust pattern spelling in both name fields. With both candidates, native plural retains `box_7`, singular/action context retains `reserve`; Rust originally retains the pattern in plural metadata.
- After: all seven ordered `OBS` streams agree: altered-addition, altered-noaddition, altered-literaladdition, target-addition, target-noaddition, target-literaladdition and boundary. All seven fixtures load and both request phases complete without error or intervention. Native phase success `1` corresponds to Rust `Continue`, not literal return equality.
- Fresh boundary covers decoded `box_%37`, a preceding nonmatching `box_7` with successful `box_8`, original-only, added-only, both URI orders, neither and absent arguments. Phase-two witnesses confirm match counts, saved values/names and fresh-transaction isolation. Original physical key comes from the resolved candidate, never value-based reconstruction or selector rewriting.
- Error control `error-empty-update.conf`: both reject at load. Native client exits 4 with parser failure; Rust exits 1 with structured `LoadErrorKind::Syntax`, `invalid target update list`. No transaction is executed.
- Incidental unsuccessful error control `error.conf`: native client exits 139 for malformed selector regex `ARGS_GET:/[/`; Rust returns a structured Syntax error (exit 1). Raw streams are retained, but native stdout was buffered and empty. This is not counted as a successful comparison, no native-crash investigation or UB conclusion is claimed, and the reproduction script deliberately does not rerun it. The permanent error regression uses the reliable rejected empty-update control instead.

Normalization compares ordered transaction index, phase, rule ID, expanded message and logdata (`OBS` lines). Native raw diagnostic wording/addresses are not compared. `before/` and `after/` retain raw stdout/stderr, including phase returns, source inputs and public clients.

## Reproduction and checks

From a checkout of the PR head in the reference image:

```sh
bash verification/evidence/T2657-original-pattern/reproduce.sh /tmp/t2657-reproduction
cargo test -p modsec --test target_update --locked
cargo test -p modsec --test message_logging --locked matched_vars_names_message
cargo test -p modsec --lib --locked method_fact_observation_preserves_the_phase_one_example_across_transactions
cargo +nightly fmt --all -- --check
cargo clippy -p modsec --all-targets --locked -- -D warnings
cargo rustc -p modsec --lib --locked -- -D warnings
```

Results: target_update 114 passed; grouped matched-vars-names messages 6 passed (including two new tests); exact §2.1 GET/POST/GET test 1 passed; formatting, Clippy and crate-local deny-warnings production compile passed. No broad workspace or detector/security tests run.

Clean locked build: `create_container(clean=true)` created scratch `867fe546-d396-42fe-8afb-f00530a548ff` at exact base, no preheat, no shared sccache, no `target/` before build. Copied only the three changed Rust source/test files, verified SHA-256, then ran `cargo build -p modsec --lib --locked` successfully. The same focused tests above also passed there (114 + 6 + 1). Main warmed target was preserved. Clean focused-test artifact: `064281d4-0211-438c-bb8c-eaf79a1a5b8c`, SHA-256 `173a469aec0a904311e7801c5cbfb94de3b08221192ea38ac260032789295285`. Clean-build artifact `762a6569-c988-4d12-8f7d-315b9cde662a`, SHA-256 `e7ce7fcc4a5233fd7012ec122bba5cb5d8ed82c1309e053a4f5fe65bda830944`.

`environment.txt` records stable/nightly Cargo, rustc, C++, platform, pkg-config v3.0.17, reference tarball hash and selected Cargo environment. In this actual image, inherited `/usr/local/cargo/config.toml` GNU rustflags contain mold linker flags but not `-D warnings`. They were not replaced; the additional crate-local `cargo rustc ... -- -D warnings` check enforces the required production warning policy.

## §6.4 affected-object facts (not clearance)

Changed production object: safe `modsec::evaluate::request_headers`. The added branch constructs owned metadata name bytes from the already-resolved candidate key; it calls no new unsafe or FFI object. Existing consumers include safe `modsec::state::TransactionState::{set_matched,set_plural_matched,expand_message_with_global}` and existing action macro expansion/readback. These receive a physical name already representable by ordinary literal-target metadata. No unsafe functions, unsafe blocks, unsafe impls, safety contracts, ownership/aliasing invariants, FFI inputs, FFI lifetimes, public signatures or dependencies are changed. Regex resolution/matching and capture ownership are not changed. Independent reviewer/Merger must assess the actual diff; this author inventory is not safety approval.

Scope is bounded to ordinary positive phase-one original `ARGS_GET` patterns with appended targets. Chains, multiMatch, counts and non-query families retain existing paths. Gap remains open pending independent verification.

## Current-main integration and final rerun

Main advanced during this turn to `ef6e9b41b427c1f2c9091473ac29f71cad4be730` (#1274, ordinary literal ARGS contains-key spelling). Merged cleanly as `d2a6162f0c539108b6861a7ae18300895e2e3a75`. That independently integrated branch is disjoint from this target-update pattern projection. Final `evaluate.rs` SHA-256 is `cec9c8185b14e5c6cf654fa70f40bcd73abb019df0b5139e7d6a730cd4002e4a`.

Reran all seven paired fixtures and empty-update rejection, all 114 target-update tests, all six matched-vars-names message tests, §2.1 GET/POST/GET, nightly formatting and required all-targets Clippy on the integrated source: all pass. Final logs and newly measured paired raw streams: artifact `72853a21-9de1-4f82-bb7f-4bf7241f9be4`, SHA-256 `44c7b981834fffd0ed4d8fd5c74882698602189f795d7ec443d180eb06b5cf0e`.

Also created a second genuinely clean scratch `e6e4cfd0-39a1-4b95-860d-76a68c7b268c` with no target/preheat/wrapper. Applied the complete tracked base-to-integrated-source patch (SHA-256 `68f998acd3d33ce543c57dbd33b9994bb57dc14c04ad2d1111d07e0c32b9a72c`), verified source hashes, and ran `cargo rustc -p modsec --lib --locked -- -D warnings` successfully. Final clean log artifact `436ca448-4a6d-4242-b1a0-25ca21ee7cf0`, SHA-256 `7906cf6b356cb9476786068cd676d541efa2c29bd489dbc34594238fd5f8aa1c`. Subsequent changes are evidence text/manifest only. Raw streams preserve emitted trailing spaces, including the empty final OBS field; these are intentional evidence bytes, not source formatting failures.
