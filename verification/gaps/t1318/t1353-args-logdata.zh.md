# T-1353：保留请求参数的 logdata

## 范围与夹具

本文单独记录 T-1353 对普通规则消息保留的 keyed `%{ARGS:...}` 插值行为，不修改共享的 T-1318 或 T-1347 复现。原始缩减配置 `minimal-rust.conf` 由原版与 Rust 客户端原样读取，其 SHA-256 为 `369c903b960cd3b40a613f42a6e5dc81ce5f3fe6ccea67f267396577b7f2d274`。

每个新事务中，两端均发送合成的 `POST /fruit?q=plum HTTP/1.1`，并提供相同的 `Content-Type` 和 `Content-Length`。用例为 application/json 的 apple（17字节）、pear（16）、fig（15）、新事务 pear（16），以及 text/plain 新事务 pear（16）。仅执行请求头、请求体和日志阶段；不调用连接或响应阶段。配置在阶段1显式选择 JSON，并在阶段2消息中用分隔符记录 `ARGS:json.fruit` 与 `ARGS:q`。

## 原版公开行为观测

未经修改的公开 ModSecurity v3.0.17 客户端读取 `tx.m_rulesMessages[].m_data`；Rust 客户端读取保留的 `RuleMessage::logdata`。两端均实际保留规则1318102的阶段2 logdata。配对输出中所有用例均有 `q=plum`；已选择 JSON 时 pear、fig 的 fruit 值均保留，超过上限的 apple 与未选择 JSON 的纯文本 pear fruit 值为空。新事务 pear 再次得到 pear，体现事务状态隔离。原版还输出 `processor=JSON`，Rust 的 processor 投影为空；这一无关差异尚未解决，本记录不宣称完整 logdata 兼容。

## 源码、输入与命令

- 原版源码：`args-logdata-native.cpp`；Rust 源码：`crates/modsec/examples/t1353_args_logdata.rs`。
- 直接客户端原始输出：`args-logdata-native.stdout`、`args-logdata-native.stderr`、`args-logdata-rust.stdout`、`args-logdata-rust.stderr`。
- 环境：`args-logdata-environment.txt`。
- 两端使用相同的物理文件 `verification/gaps/t1318/minimal-rust.conf` 和以上顺序的合成输入。原版使用 `g++ -std=c++17 -Wall -Wextra -Werror ... $(pkg-config --cflags --libs modsecurity)` 编译；运行命令及精确调用见环境记录。
- Rust 复现：`cargo run -p modsec --example t1353_args_logdata --locked -- verification/gaps/t1318/minimal-rust.conf`。

原始及缩减的 T-1318 夹具历史保留于 `README.en.md`；T-1347 独立的 `INBOUND_DATA_ERROR` 证据也仍在该文件中。本后续记录不替换任一既有材料。
