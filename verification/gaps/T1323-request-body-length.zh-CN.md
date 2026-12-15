# T-1323——请求体处理后的长度

- 类别/状态：局部语义差异核查；**实测无差异，排除**。
- 范围：显式请求体处理后的普通 `REQUEST_BODY_LENGTH` 阶段二行为；区分空候选、无请求体和实际字节；另测缺失集合成员。
- 发现版本：`7dba4061dfa23551860016729050b0fceddf7147`（阶段一工作）；本次变更加入阶段二探测与回归。
- 输入及共享夹具：`verification/gaps/evidence/T1323/rules.conf`；Rust 回归和原生客户端使用完全相同的物理文件。每例使用全新 POST：省略请求体、显式空请求体、`apple`。
- 预期/原生/Rust 可观察结果：省略和空请求体匹配 `@eq 0`（状态 461）；`apple` 匹配 `@eq 5`（状态 462）。请求头阶段继续；显式请求体处理触发标记。Rust 中缺失的 `REQUEST_HEADERS:X-Missing` 不匹配 `@eq 0`，继续执行。
- 复现、环境、源码、原始证据及限制：见 `verification/gaps/evidence/T1323/README.md`、`native.cpp`、`native.raw` 和 `rules.conf`。
- 根因：在实测范围内未发现；现有 Rust 行为一致。未改变引擎行为。这是有持久证据的排除，不代表已证明普遍兼容。
- 回归：`crates/modsec/tests/body_length_t1323.rs`。
