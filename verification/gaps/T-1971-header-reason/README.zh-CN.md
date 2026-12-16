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
