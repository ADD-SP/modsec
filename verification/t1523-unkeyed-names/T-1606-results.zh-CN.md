# T-1606 配对证据（作者自测）

## 范围与方法

这是针对现有合成夹具的本地、无害配对检查，并非对不可用的 #827 原始输入进行重放。物理输入为 `native/rules.conf`、`native/cases.tsv`、`native/minimal.conf` 和 `native/minimal.tsv`；`native/native.cpp` 是未经修改的公开 C++ API 客户端。Rust 源码回归为 `crates/modsec/tests/header_name_selectors.rs` 中的 `unkeyed_name_candidate_effects_replay_every_request_and_response_match`。使用 fruit 标签，头部值特意与标签不同。未使用网络、插桩、外部流量；本次未修改直接保留、键控选择或链路路径。

## 结果

环境：已安装的 `pkg-config modsecurity` 报告版本 3.0.17。原生命令：`cd verification/t1523-unkeyed-names/native && ./reproduce.sh`；退出码 0，检查器报告 `PASS: ten measured native cases; msg/data identical; direct none/lowercase and later TX assertions; empty headers`。原生输出包含请求和响应的直接及后续 `msg`/`data`，包括 lowercase 转换；检查器验证内容和顺序。这是该夹具上的原生公开 API 行为证据。

Rust 回归命令：`cargo test -p modsec --test header_name_selectors unkeyed_name_candidate_effects_replay_every_request_and_response_match -- --exact`；退出码 0，1 项通过、7 项过滤。提交的断言分别观察 A,B,A 与反向顺序下的直接匹配名称上下文及后续 TX trace/value，并覆盖请求和响应阶段。父提交 `9ff2af01407f76338987a72ee2164aadb55d1713` 的先前实现源码未将两个 NAMES 家族纳入逐候选重放家族列表；本次将其加入既有路径。这是源码层面的前后差异证据，并非对父版本执行这一全新测试的捕获结果。

保留的 T-1523 夹具也检查直接 msg/data 保留。候选重放改动未触及插值/日志保留代码：原生直接 `msg`/`data` 通过；Rust 既有 `unkeyed_header_name_match_context_keeps_selected_spelling_and_tx_snapshot` 回归断言请求和响应直接保留上下文。新的 TX trace 测试单独覆盖修复的逐候选副作用。不能声称同一物理源码夹具已在两个 Rust 修订版上执行；Rust 回归目前内嵌规则，而非读取原生 `.conf`/TSV。

## 局限与 unsafe 范围

这是定向证据，不是完整 v3.0.17 兼容性证明。唯一修改的生产文件为安全 Rust `crates/modsec/src/evaluate.rs`；测试改动也是 Rust。该路径影响普通候选求值及既有 TX 写入重放辅助代码，**不**调用或修改 `header_index_order.cpp` / `modsec_header_indices`，也未新增 unsafe 块、unsafe 函数或 unsafe impl。本次 diff 不影响 §6.4 对象。直接宿主读回、键控目标、链执行及整组头值选择器不属于本增量。
