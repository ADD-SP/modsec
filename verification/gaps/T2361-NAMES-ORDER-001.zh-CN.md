# T2361-NAMES-ORDER-001 — 交错重复普通查询名称的选择

状态：**限定范围的实现和永久分组回归已提交；参与设计的 Designer 精确检查点 AFTER 对照已归档。** 相关背景：T2255-NAMES-PATTERN-001。

## 公开观察与范围

问题来自公开 PR #1088 评论 #7805910359（已读取至讨论最后一页）。该评论报告：普通 `ARGS_GET_NAMES:/^m/` 处理 `/orchard?melon=GUAVA&mango=PLUM&melon=PEACH` 时，原版 v3.0.17 将 `mango` 保留为选中候选及后续 TX 名称，而测量中的 Rust 端保留 `melon`。两端计数均为 3，候选动作均执行三次。公开报告还给出了反向顺序、操作符限制及大小写/reset 控制。报告提供了精确触发 URI 和代表性的完整规则；其他细节依据公开 fenced 规则忠实重建，不声称是历史原始字节。此处不声称持有历史私有工件或 inode 连续性。

生产调整仅限于斜线模式选择的普通 `ARGS_GET_NAMES` 候选及其保留的选中名称元数据/动作顺序。不改变裸名称、字面量选择器重复动作数、ByMsg、`ARGS_GET` 值投影元数据、chain/multiMatch、操作符 regex 匹配或 bridge 契约。既有 #1088 `HaMpEr`、#1105 裸名称/字面量以及相关控制均保持独立。

参与设计的 Designer 完整 source/raw/normalized 证据保存在 [`evidence/T2361-NAMES-ORDER-001/`](evidence/T2361-NAMES-ORDER-001/)。原任务 fork 的公开观察为 91/103；精确生产 AFTER `43ecc2c637ce1361cf9e3e73b00853642f5f9073` 的原始 103 项和新增 16 项区分用例均一致（共 119/119）。两个端点的数值计数及命中计数为 103/103 一致。Designer 复用了先前配对测得的原版 v3.0.17 数据，并在精确检查点重新测量 Rust；未声称重跑 native 或历史 inode 连续。此证据来自参与实现的作者侧，不是独立验证或验收。

## 复现与测试

永久测试位于现有共享 `request_count` 测试二进制：`interleaved_repeated_pattern_name_retains_native_selected_candidate`。它覆盖公开交错输入、反向顺序、同拼写重复、标签变化、大小写形式、混合重复、payload 变化、新事务、无命中及操作符限制；断言选中消息值/名称和后续 TX 状态，而不只是数值计数。复现命令：

```sh
cargo test --locked -p modsec --test request_count interleaved_repeated_pattern_name_retains_native_selected_candidate
```

当前实现按原始查询名称出现映射中的 `collection_indices` 顺序排列选中的结果，同时保留各条目的元数据；最后一个匹配的有序候选提供可观察的匹配上下文。查询动作序列采用执行器效果应用所需的对应反向顺序。没有测试字符串识别或固定名称顺序。

## 当前端点与验证限制

实现端点：`43ecc2c637ce1361cf9e3e73b00853642f5f9073`。`cargo test --locked -p modsec --test request_count` 通过（158 项）；`cargo test --locked -p modsec --test phase1 three_independent_transactions` 通过（选中的 §2.1 测试 1 项）；`cargo build --locked -p modsec` 通过；`cargo clippy --locked -p modsec --all-targets -- -D warnings` 通过。`cargo +nightly fmt --all -- --check` 未通过，原因是既有 `crates/modsec/tests/grouped_sources/custom_count_operator.rs` 格式差异及 `crates/modsec/tests/rule_origin.rs` 模块排序差异；未修改无关格式。精确检查点 AFTER 配对是参与设计者证据，不是独立验证。

本次未新增或修改 FFI 或项目自有 `unsafe` 代码；未发现受影响的 §6.4 对象。本记录仅限上述窄范围，不声称普遍兼容或整体 Gap 已关闭。范围不含测试套件、场景、外部流量、插桩、干预、真实策略或安全测试。
