# T-1971：请求头相等比较的结构化原因

## 修改前／反例

公开 PR #871 讨论项 #7781764370 记录了缩减规则 `REQUEST_HEADERS:X-Label @streq kiwi`、ID 196302、普通 `phase:5,pass,log`。在其测量的主线 SHA `d4f22bffccf9084218b6bf12dad6f06e1b3acda7` 上，原生保留记录的 `m_match` 包含 `Operator StrEq`、操作数 `kiwi`、所选变量 `REQUEST_HEADERS:X-Label` 和值 `kiwi`；原生 `m_reference` 为 `v36,4`。Rust 并行保留记录有正确消息/上下文/来源，但 `message_match_reason(index) == None`。这是公开讨论记录的修改前反例；不声称可重建原生数值引用位置。规则和完整原始证据见该公开讨论项。

## 修改后：有限范围配对观测

`shared.conf` 和 `input.tsv` 是两个客户端读取的完全相同物理文件。仅含合成、无害的 `X-Label` 值 `kiwi` 与 `plum`；没有外部流量、回调、插桩、安全规则、真实策略或外部接收端。加载一条 phase-five pass/log 规则。两个客户端按输入顺序执行普通阶段及 phase-five logging，每行使用独立事务。

已安装原生库：`pkg-config --modversion modsecurity` 为 `3.0.17`；`ModSecurity::whoAmI()` 为 `ModSecurity v3.0.17 (Linux)`。`/usr/local/lib/libmodsecurity.so` SHA-256 为 `e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`。C++ 编译器 `Debian 14.2.0-19`。Rust/Cargo：`rustc 1.100.1 (20ddd0171 2026-11-25)`、Cargo `1.100.1 (3acc79c0c 2026-11-05)`。Rust 源码使用当前工作区 API 编译，不使用归档可执行文件。

在仓库根目录运行的命令（临时 manifest 使用 `modsec = { path = "$PWD/crates/modsec" }`，并复制根 `Cargo.lock`）：

```sh
c++ -std=c++17 /tmp/t1971/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1971/native
/tmp/t1971/native /tmp/t1971/shared.conf /tmp/t1971/input.tsv > native.out 2> native.err
RUSTFLAGS='-D warnings' cargo run --quiet --offline --manifest-path /tmp/t1971/Cargo.toml -- /tmp/t1971/shared.conf /tmp/t1971/input.tsv > rust.out 2> rust.err
```

观测顺序为 `kiwi`、`plum`。原生对 kiwi 保留一条消息，对 plum 无消息；原生 `m_match` 识别出操作符/操作数/变量/值，本缩减夹具的 `m_reference=v29,4`。Rust 返回 `Continue`，以 `RequestHeaderEquals` 暴露精确选中键身份，以及匹配值和期望值 `kiwi` 的字节数组；plum 无消息。Rust 运行时 stderr 为 0 字节；原生现有被动默认诊断为 489 字节（未修改捕获于 `native.err`）。这确认没有新增 Rust 核心打印。该缩减请求选中的头字段较少，因此原生引用编号不同于较完整的公开示例；数值引用不是源码跨度，Rust 不会伪造它。

原始有序输出、stderr、源码、共用物理规则和输入均保存在本目录。可用 `sha256sum *` 重算哈希。此配对运行范围有限，不证明其他操作符、转换/链式规则、所有重复匹配、多 phase 对照、并发事务或完整 logging/finalization 行为兼容。永久 API 回归为 `crates/modsec/tests/rule_messages.rs::request_header_equality_reason_tracks_the_successful_literal_candidate`。

## 补充配对矩阵（2026-12-16）

上面的原始小型复现保持不变。另有一次全新容器中的公开客户端测量作为补充；全部源码、双方共用的物理规则/输入夹具、命令、版本、有序原始 stdout/stderr、规范化器、产品锁文件、来源核验和 SHA-256 清单均保存在 `matrix/`。完整范围、限制和逐项命令记录见 [`matrix/REPORT.md`](matrix/REPORT.md)；在兼容工作区可运行 `bash matrix/reproduce.sh` 复现。测量使用报告中记录的准确产品端点，双方客户端均从所含源码编译，未修改产品检出。

矩阵涵盖正例、未匹配、键名大小写变化、空字段和重复字段（包括唯一匹配与歧义匹配）、缺失请求头、no-log、多阶段记录、新事务顺序和重复 phase-five 控制；另比较有限的转换、否定、contains 及不支持/加载错误案例。原始矩阵记录了当时 Rust 对歧义重复字段的行为。修复新增 `RequestHeaderEqualsMultiple`，按观察顺序保留 evaluator 的匹配名称/值候选及字面操作数，不分配物理 occurrence ID，也不选择某个 occurrence。修复后的精确配对反例及原始记录见 [`matrix/repeated-ambiguous/`](matrix/repeated-ambiguous/REPORT.md)。no-log/缺失案例没有可寻址的逐消息原因；拒绝加载后没有事务。错误仅来自自然拒绝的输入（未强制制造运行时故障）。Rust 运行时 stderr 仍为空。原生数值引用按原样保存，不映射为虚构的 Rust 跨度。这仍是有限的合成公开观测，不代表一般引擎兼容性，也不声称 phase-five finalization 等价。

## §6.4 受影响对象审计

实现差异仅修改 `crates/modsec/src/evaluate.rs`（从已经成功的 `matched_values` 生成保留解释）和 `crates/modsec/src/lib.rs`（公开枚举/文档）。没有新增或修改 `unsafe`、FFI 声明、unsafe 块/impl 或调用点。可达性审计：`header_streq_reason` 消费普通 REQUEST_HEADERS 候选求值路径已产生的成功值；没有新增 evaluator 调用、变量投影、指针操作或项目自写 unsafe 代码路径。对既有 `variables::header_indices` 和 detector wrapper 的间接可达性与本差异之前相同；此原因读取功能未修改或新增其可达路径。因此本差异没有受影响的 §6.4 unsafe 对象。这是源码/差异可达性评估，不是安全测试，也不对无关既有变更作结论。
