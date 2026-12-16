# Participating designer: actual prior/current Rust runs

This adds actual Rust public-API measurements to the unchanged native evidence in README.md. It is NOT independent verification. No repository or PR edits, new production dependencies, unsafe, source instrumentation, network, security testing or intervention queries. Native outcomes were reused, not rerun.

## Exact subjects and reproduction

* Before: `2ffe881383ac63e88028a931505c3ae095dae9bf`.
* After: `740c33acc01b4ed860ee20a0f6e7f40b474c674c`.
* `run-rust.sh /workspace` reproduces using a local Git repository with these objects; the script never fetches. Source copies are `/tmp/t1706-before` and `/tmp/t1706-after`, separate targets `/tmp/t1706-target-before` and `/tmp/t1706-target-after`. No targets, executable binaries or Git databases are in this archive.
* Each copy receives ONLY `rust_client.rs` as `crates/modsec/examples/t1706_operand.rs`. Production sources and Cargo.lock are from the exact Git archive. The same physical extracted `rules/*.conf` and `inputs.txt` used for native evidence were passed unchanged to BOTH Rust executables, including original/minimal pairs.
* Builds actually executed separately: `cd /tmp/t1706-before; CARGO_TARGET_DIR=/tmp/t1706-target-before RUSTFLAGS='-D warnings' cargo build --offline --locked -p modsec --example t1706_operand` and the corresponding `after` command. Both succeeded, with raw separate logs; no Clippy, formatting or cargo test invocation was performed. These are consumer build/execution measurements, not a substitute for author/regression/independent checks.
* The execution command for each fixture was `/tmp/t1706-target-{before,after}/debug/examples/t1706_operand /tmp/t1706-pair/t1706-position/rules/CASE.conf /tmp/t1706-pair/t1706-position/inputs.txt`, redirecting to its `rust-raw/{before,after}/CASE.txt`. `run-status.txt` records every process exit. 24 accepted configurations x 8 ordered fresh transactions completed on each revision; the explicit empty literal configuration rejected loading on both with exit 3. Exit 0 means observations completed, NOT all phase calls succeeded: runtime errors remain explicit in raw and normalized output.

## Public host order and normalization

One loaded ruleset is reused per config. Every fresh request constructs URI/method/protocol and connection metadata; public connection, request-header and request-body processing run in that order, with retained ID/msg/data and transaction readbacks after headers/body. Even after phase errors, body is called and its actual `PreviousExecutionFailed` is retained, not suppressed or skipped. Rust URI setup is construction, not a separate processURI stage. No response/logging stages were added because the unchanged native source measured request stages only.

`compare-rust.py` preserves raw separately and normalizes only representational differences: C++ phase return 1 versus Rust Ok(Continue), C++ byte strings versus Rust byte vectors, optional message fields versus C++ strings. It compares ordered final retained ID/msg/data and TX hit/later/observed readbacks, requires successful request stages for compatibility, and retains actual error details. Rust has no equivalent native server-log callback used here: ordered retained records are compared, not claimed as callback equivalence. Singular MATCHED_VAR host readback selectors return UnsupportedSelector on BOTH Rust endpoints; those explicit errors are retained and are NOT normalized to native absence. Continuation rule outcomes remain the public witnesses for transient singular context. This selector/API limitation is excluded from the 144 full supported-observation comparisons, not silently called compatible.

## Actual findings

* Current endpoint equals native for all **144 transactions in 18 in-scope configurations**, including original/minimal two-/three-link value/name fixtures, latest/starter literal controls, missing named arguments and fresh transaction reset. Equality covers ordered retained ID/msg/data, request-phase success and supported TX readbacks.
* Three-link ordinary RHS sees latest transformed `pear` / `ARGS:b`, not transformed starter `apple` / `ARGS:a`: native/current hits 1,7,8; starter literal controls hit 2. Two-link value hits 3; name hits 2,3. Positive/negative witnesses and final repeated fresh request agree. Before has MissingVariable for reached macro operands and no hits; missed earlier links avoid the error.
* Current missing named continuation target is an ordinary nonmatch, with later marker and downstream execution preserved, matching native. Before can error before reaching the missing target. Missing named starter stays an ordinary nonmatch on both.
* **48 transactions in six standalone/later-macro configurations remain different** by the expressly preserved missing-context boundary: fresh_value, fresh_name, later_matched, later_matched_name, later_failed, later_failed_name. Both Rust endpoints report MissingVariable at the standalone RHS; body then reports PreviousExecutionFailed. Native expands absent singular context to empty, completes processing and matches explicitly empty values. Current fixes preceding chain matches in later_matched cases, but does not change this later-rule boundary. No global compatibility claim or gap closure is made.
* Explicit empty `@streq` rejects loading on all subjects; not treated as an accepted literal equivalent to an empty macro expansion.

See `comparison-summary.txt`, `comparison.tsv`, `normalized.json`, `rust-comparison-check.txt`, `rust-environment.txt` and all original/new raw logs. Environment capture is limited to public versions, explicit build configuration and lock hashes; no full environment dump. Source/license/advisory checks in native evidence are reused and limited as documented; no remote-current database claim. No direct or indirect project-authored unsafe change was made by these scratch measurements; production implementation impact remains author's responsibility.

## 中文（相同范围）

本补充为参与设计者实际执行的 Rust 修正前/后对照，不是独立复验。原版结果复用，不重复执行。精确版本、离线锁定构建、独立 source/target 目录和共享物理输入见上文及脚本。两次 consumer 构建成功；没有运行 cargo test、Clippy 或格式检查，不能替代作者检查。每端 24 个接受配置各执行 8 个全新事务，另一个空字面量配置预期拒绝加载。

当前版本 18 个范围内配置共 144 个事务在支持的可观察结果上一致：请求阶段成功、按序保留 ID/msg/data、TX 读取。三段链读取最新转换后的 pear/ARGS:b，非首段 apple/ARGS:a；两段链值和名字的正反例、命名参数缺失及新事务均一致。旧版本实际出现 MissingVariable。六个独立或后续规则宏配置共 48 个事务仍保留缺失上下文差异；Rust 显式报错，原版空展开并继续执行。不宣称关闭该差异。

Rust 单值 MATCHED_VAR 的宿主 readback 不支持，错误原样保留，不把它规范化成原版变量缺失；链续段匹配仍提供公开结果证据。没有把 Rust 保留消息冒充原版回调等价。错误后实际调用 body，保留 PreviousExecutionFailed，不吞错或跳过执行。证据包仅源码、配置和原始/规范化结果，无二进制、targets 或 .git。无仓库修改、网络、安全测试、插桩或新增依赖；实现者仍需自行核对生产改动的间接 unsafe 影响。

## Follow-up after operator-scope review

The previous after endpoint was rerun at `740c33acc01b4ed860ee20a0f6e7f40b474c674c`, which gates match context to `MethodOperator::String` and retains the same measured observations. The `after` raw logs and process statuses were regenerated at this SHA using the commands above; the unchanged native raw logs remain byte-identical. Author regression checks on this revision include the 11-case dynamic operand target, locked workspace tests, warnings-denied workspace build, all-target Clippy with warnings denied, and nightly formatting. The review response narrowed context propagation for regex/numeric/custom operators; no behavior for those operators is asserted by the native experiment.
