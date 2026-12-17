# T-2375 evidence index and endpoint disposition

This directory combines public #1115 source provenance, participating Designer measurements, and the author implementation record. It is finite, synthetic fruit-label conformance evidence, not full compatibility or independent verification. The exact public comment is retained at `public-comment.md`; `public-origin.json` and the source report verify/extract its published examples. Surrounding historical fixture bytes were unspecified and are explicitly reconstructed. No private evidence or historical inode identity is claimed.

## Evidence snapshots

| Endpoint | Meaning | Source records |
|---|---|---|
| BEFORE `4b6b4aca75ef15dcb07c9f17d38714fdceebdb67` | Rust/native baseline: Rust accepts 17, native 18, seven load mismatches; 14 common accepted cases have 280/280 equal ordered message snapshots. | `REPORT.md`, `before/*`, `before-normalized.json`, shared `fixtures/`, `client.rs`, `native.cpp`, `run.py`, `analyze.py`. Archive receipt `0c7969b6-e903-477a-b73a-b61d2026e25d`, SHA-256 `5f271a0cf1f19cd426b4cb77e9467e16113223c1ae25cc01f6a16f9a1d01fbb5`.
| AFTER `c4337e267138c1c507d9a680ee4639b8b5da54aa` | Empty-single admission fix: 18 common accepts, 360 snapshots equal; four empty-single mismatches resolved. It introduced double-empty admission vs native; three single-multiword mismatches remained. | `designer-40258f7/AFTER-c4337e2.md` and its raw archive records. Combined artifact `4d9c0c0e-c605-4c2d-b332-9efc33cf60a3`, SHA-256 `5fbca0132b023b9934e28e32bff802f7644c96eae3c0c050a11a8bd5df25993e`.
| AFTER `40258f715bb7c2c25b118398bdb5a5f1e2b59552` | Multiword restriction resolves the three multiword splits; empty-single still resolves. `""` still incorrectly admitted by Rust (native rejects); the original analyzer failure and separate characterization are retained, not represented as parity. | `designer-40258f7/AFTER-40258f7.md`, `final/*.stdout`, `final/*.stderr`, normalized data, raw build/environment logs, scripts, sources and fixtures. Artifact `b385f98f-c44f-4c93-a5bf-48352fa907b5`, SHA-256 `eb5793153eaa3aa93ac45f714f78bb75fcc64089e3c4952ec6f926266e070fb8`.
| Current author checkpoint `530eb1ab8cc1d4def4661eb3bc3694a051aa5412` | Added a ByMsg-only guard rejecting empty double quotes while retaining empty single quotes. Designer exact-checkpoint AFTER is requested; do not infer this result from prior endpoints. | Permanent Rust regression in `crates/modsec/tests/target_update.rs`; see both T2375 gap records. Exact paired AFTER pending.

## Public behavior and controls

The public selector examples include `SecRuleUpdateTargetByMsg 'golden damson' ARGS_GET:hamper` and `SecRuleUpdateTargetByMsg '' ARGS_GET:hamper`. The shared reconstructed fixtures use the public ordinary `DaMsOn`/`damson` message and four ordered URI inputs. Paired clients read the same physical rule files and shared input file. Raw phases retain public ordered IDs, message, data, and tags; phase-2 TX readback is a later visible effect. The included malformed target tests source attribution to the included child. Empty selector discrimination uses both (a) a rule without a message that actually matches and produces a phase-2 TX effect, and (b) the nonmatching and explicit-empty-action controls. Explicit `msg:''` is rejected by native, so no admitted explicit-empty-message behavior is claimed.

The clean archive snapshots include endpoint commands, version/environment allowlist, file byte/hash/device/inode manifests, exact source clients, reproduction scripts, raw ordered stdout/stderr, normalized results and assertions. Source archive restoration after isolated workspace reset matched all preserved input byte hashes; no inode-continuity assertion is made across reset. Public runtime library was installed unmodified v3.0.17; it was not independently rebuilt or byte-certified against source. No suite, security test, real policy, traffic, credentials, instrumentation or intervention call was run.

## Author checks (current task source)

- `cargo test --locked -p modsec --test target_update`: 59 passed.
- `cargo test --locked -p modsec --test rule_origin`: 133 passed, including Include attribution; focused `load_error_ranges::included_single_quoted_bymsg_target_error_maps_to_child_line_in_order` passed.
- §2.1 existing `cargo test --locked -p modsec --test phase1 three_independent_transactions -- --exact`: 1 passed.
- `cargo build --locked -p modsec`: passed; `cargo clippy --locked -p modsec --all-targets -- -D warnings`: passed after the final empty-double guard.
- `cargo +nightly fmt --all -- --check`: passed after formatting the existing `custom_count_operator.rs` assertions and `rule_origin.rs` module ordering; `target_update.rs` and `statement.rs` are formatted.
- `cargo test --workspace --locked`: failed at unrelated `target_exclusions::compiled_selectors_apply_exclusions_to_borrowed_candidates` (`Compiled::new("REQUEST_HEADERS|!REQUEST_HEADERS:/[/")` unexpectedly succeeds). This is not in the touched parser or test target; no scope-broadening fix was attempted.

The dedicated clean container was pinned at the initial task endpoint `c4337e2`, not the current task checkpoint. The exact current `statement.rs` and `target_update.rs` bytes were copied into that clean checkout (SHA-256 respectively `c5fd56ce5beb848219789efa2643a9613d4a6a31fdf42cd5e17b69de45fc38d8` and `6e0599b5ad462772427e19c3c275ae3cdbdeb58a3e2148209c9edf27c8440b57`); on those source files, clean `cargo build --locked -p modsec` and `cargo test --locked -p modsec --test target_update` passed (59/59). This demonstrates a fresh build of the changed source, not a clean checkout of the current commit. No new FFI or unsafe object; §6.4 impact none.
