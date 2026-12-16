# T-1360 补充：保留请求体错误 logdata

本文是 T-1318 原测量的补充，不替代完整 native 夹具、缩减后的双端夹具或原始输出。

Driver 更正后的 native 证据见 #714 上的公开评论 #7753572847（此前对齐的 logdata 快照为 1318102，native 源码快照 7888255c）。该证据报告 native 超限输入有**两项**问题：观测到的 `REQBODY_ERROR` 值为 `0`（而非 `1`），且 native 诊断原因为 body-limit，而不是 Rust parser 原因。因此，原文件中关于错误状态一致的较宽结论无效，问题仍未解决。此前 Rust 示例客户端只打印展开后的消息文本，不打印 `REQBODY_ERROR` logdata，不能作为 Rust logdata 证据。

新增永久回归
`crates/modsec/tests/request_fields.rs::json_no_files_limit_retains_measured_error_message_without_changing_parser_policy`
直接保留 `logdata:%{REQBODY_ERROR_MSG}` 展开值并检查精确字节，同时检查强类型错误访问器。上限 16 时，合法的 16 字节 `{"fruit":"pear"}` 无错误、字段可解析且没有诊断消息。合法的 17 字节 `{"fruit":"peach"}` 在 Rust 中令 `request_body_error()` 为真，返回实测 body-limit 文本，不解析超限 JSON，并在消息 logdata 中保留相同字节。之后新建的 pear 事务仍无错误。该测试本身不对 Rust 的 `REQBODY_ERROR` 变量展开作结论；此前夹具另有相关观测记录。

请求体策略仍区分普通总上限与可选非文件上限：总上限决定宿主拒绝，非文件上限可设置 inbound-data 错误但不触发拒绝。任意 inbound-data 错误都会跳过处理器解析，包括总上限下的部分前缀；并非仅限 no-files 分支。本次未更改该策略。现有 `BodyPolicy` 测试覆盖 `ProcessPartial` 返回非空的受限检查前缀；本文不声称 inbound-data 错误后处理器会解析该前缀。此处是明确披露的行为边界，不是新发现的总上限兼容性差异。

作者工作版本上的精确回归命令：

```sh
cargo test -p modsec --test request_fields json_no_files_limit_retains_measured_error_message_without_changing_parser_policy -- --exact
```

结果：1 通过、0 失败（request_fields 目标，过滤 86 项）。Rust 原始字节通过 `Transaction::message_logdata_bytes(0)` 断言；并非依赖格式化调试输出。未修改夹具上限、状态码或请求输入策略。这是作者回归，不是独立 native 复测。双端观测及其局限见 #7753572847。
