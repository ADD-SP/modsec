# ARGS-QUERY-NAME-PLURAL-TX-001

- **Category:** Compatibility regression
- **Status:** Implemented on T-2421 checkpoint `189c941e8c2d409435bc4c84b84338780c7d5cbf`; paired AFTER measurement and independent review pending.
- **Scope:** Ordinary, non-chain slash `ARGS_GET_NAMES:/.../` rules that copy `MATCHED_VARS` or `MATCHED_VARS_NAMES` into TX. Count, response, method, chain, bare-name selectors, and other selectors are excluded.
- **Discovery:** Public PR #1150 comment #7808314093; actual public fenced reproducer retrieved with `read_discussion` through `next_offset=null`.
- **Historical source bytes:** Not available and not required. The exact public fenced config, URI list and client sources were preserved and hash-checked; no historical binary or inode continuity is claimed.
- **Fix:** Keep the rule's plural query-name projection associated with the first physical selected request occurrence through setvar macro expansion, independently of scalar `MATCHED_VAR` candidate selection. Existing scalar selection and retained producer logdata are preserved.

## Bounded observations

The public six-URI minimal fixture uses fruit-label query names and ordinary pass/log rules. At integrated `ad0f0ccdd6d089015a29d81a26fb74a7f2c481ce`, native producer logdata and Rust producer logdata agreed, but TX copies of plural value/name were wrong immediately and in phase 2 for four inputs. The immediate pre-#1150 parent `499c38247b7d8630c73548439b1f9694ecc49d76` had the converse scalar mismatch while those plural copies agreed. This establishes a scoped observable regression, not a general compatibility conclusion.

The author-side BEFORE archive also records the actual task base `b89299cfadfd5285fc33b4433b5ee2bbbef4adfd`, shared physical fixture hashes, source-build commands, native v3.0.17 observations, raw ordered outputs, normalized projections, bounded controls, versions and limitations. It is participating-author evidence, not independent verification. Archive SHA-256: `6f8f84ba40a8199910f37326158e3aa36096c379a24ed57f2daadff1fb481f96` (`evidence/author-before.tar.gz`).

Permanent grouped regression: `crates/modsec/tests/request_count.rs`, `slash_query_plural_setvar_copies_keep_physical_match_context`. It checks the public interleaved and reverse-order examples, singleton and no-hit controls, producer logdata, immediate TX readback, phase-2 readback, and retained messages. Existing scalar/order regressions remain in the same `request_count` test binary.

## Implementation and validation

The bounded implementation uses original query-name occurrence order to choose the plural association, and retains that plural projection while this ordinary slash selector expands its rule actions. Scalar context remains independently selected. The query-name ordering path still reaches `variables::collection_indices` and the typed CXX `header_indices` bridge, indirectly affecting §6.4 reachability of the safe wrapper and the bridge declaration/native implementation. No FFI signature or unsafe source was changed; current-head per-object Safety evidence is still required.

On checkpoint `189c941e8c2d409435bc4c84b84338780c7d5cbf`, `cargo test --locked -p modsec --test request_count` passed (160 tests), `cargo build --locked -p modsec` passed, `cargo test --locked -p modsec --test phase1 three_independent_transactions` passed (1 selected §2.1 test), `cargo clippy --locked -p modsec --all-targets -- -D warnings` passed, and `cargo +nightly fmt --all -- --check` passed. The paired AFTER observation and independent review are not claimed here until their exact-checkpoint evidence is received.

## 中文摘要

- **类别：** 兼容性回归
- **状态：** 已在 T-2421 检查点 `189c941e8c2d409435bc4c84b84338780c7d5cbf` 实现；等待修复后对照和独立审查。
- **范围：** 普通、非链式斜杠形式 `ARGS_GET_NAMES:/.../` 规则将 `MATCHED_VARS` 或 `MATCHED_VARS_NAMES` 复制到 TX 的情形。不包括计数、响应、方法、规则链、裸名称及其他选择器。
- **发现：** 公开 PR #1150 评论 #7808314093；通过 `read_discussion` 翻页至 `next_offset=null` 获取原始围栏示例。
- **历史源码字节：** 不可用且非必要。已保存并校验公开围栏中的规则、URI 输入和客户端源码；不声称拥有历史二进制或 inode 连续性。
- **修复：** 在 setvar 宏展开期间保留复数查询名称投影与请求中首个物理命中位置的关联，使其独立于单数 `MATCHED_VAR` 候选的选择；保留现有单数选择和规则日志数据行为。

公开六条 URI 的最小示例只使用合成水果标签及普通 pass/log 规则。在集成版本 `ad0f0ccdd6d089015a29d81a26fb74a7f2c481ce` 上，原生与 Rust 的规则生产日志数据一致，但四个输入的 TX 复数值/名称复制在立即读取和第二阶段读取时错误。紧邻的 #1150 前版本 `499c38247b7d8630c73548439b1f9694ecc49d76` 则单数值不一致，但复数复制一致。这仅证明有限范围内的可观察回归，不代表整体兼容。

作者侧 BEFORE 归档还保存实际任务基线 `b89299cfadfd5285fc33b4433b5ee2bbbef4adfd`、共享物理夹具哈希、源码构建命令、未修改 v3.0.17 原生观测、有序原始输出、规范化投影、有限控制、版本和局限。该证据由参与实现的作者团队采集，不是独立验证。归档 SHA-256：`6f8f84ba40a8199910f37326158e3aa36096c379a24ed57f2daadff1fb481f96`。

永久分组回归位于 `crates/modsec/tests/request_count.rs`，测试名为 `slash_query_plural_setvar_copies_keep_physical_match_context`。它覆盖公开交错顺序及反向顺序、单例和未命中控制、规则生产日志数据、立即 TX 回读、第二阶段回读及保留日志。已有单数/顺序回归仍在同一 `request_count` 测试二进制中。

本修复仍通过 `variables::collection_indices` 和类型化 CXX `header_indices` 桥接调用查询名称顺序，因此间接影响 §6.4 中安全包装及桥接声明/原生实现的可达性。未修改 FFI 签名或 unsafe 源码；仍须获得当前 head 上逐对象的 Safety 证据。精确检查点上的修复后对照和独立审查尚未在此声明。
