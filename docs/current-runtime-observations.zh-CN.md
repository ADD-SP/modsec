# 实用指南：保留消息、集合与观察器

本文说明普通 Rust API 的投影，不将其扩展为未单独记录的原生兼容结论。请求应使用调用方持有的字节切片，并为每个请求创建新的 `Transaction`。匹配的普通规则会将展开后的 `msg` 保留在 `Transaction::messages()` 中；`message_text_bytes(index)` 提供受支持的原始字节，而 `RuleMessage::message` 是有损 UTF-8 显示投影。`logdata` 单独保留。`nolog` 不保留消息；规则未匹配时也不会产生记录。参见[保留消息字节](retained-message-bytes.zh-CN.md)和[消息归因](retained-message-attribution.zh-CN.md)。

集合赋值会在其执行点影响事务当前集合绑定，并按集合作用域供后续求值读取。TX 状态属于单个事务；GLOBAL/RESOURCE 状态使用显式引擎绑定，可跨事务可见。`initcol` 在动作执行点生效，因此后续动作和规则可观察到有序效果。不要从 TX 示例推断持久性。键选择、存在性、空值、过期及赋值边界见[作用域过期](expirevar-scoped-collections.zh-CN.md)、[未绑定 RESOURCE 赋值](resource-unbound-assignment.zh-CN.md)以及 crate 文档 `GLOBAL_COLLECTIONS.md` / `RESOURCE_COLLECTIONS.md`。

`SecDefaultAction` 向符合条件的普通规则提供可继承动作；规则显式动作优先。默认 `setvar` 表达式在运行时基于当前事务状态求值，而非加载时冻结。默认动作仍受阶段和匹配条件影响；普通规则未匹配时不会执行继承赋值。参见[运行时 TX 默认值](default-action-runtime-tx.zh-CN.md)和[阶段消息投影](phase-default-message-position.zh-CN.md)。

注册的 `Observer` 同步运行，并要求线程安全（`Send + Sync`）；回调事件数据仅在回调期间借用。普通规则、消息和赋值通知报告引擎事件，不代表宿主日志 I/O 或审计日志。阶段诊断只报告有限的类型化结果，不包含请求字节或错误文本。若需在回调后保存借用切片，请先复制。详见[观察器指南](observer.zh-CN.md)。

## 本地定向回归命令

使用完整 Rust 测试名和 `-- --exact` 运行单项测试。下列选择器已针对当前测试二进制核对：

```sh
cargo test --locked -p modsec --test collection_state global_regressions::global_keyed_reader::global_dotted_and_colon_readers_share_engine_collection_across_transactions -- --exact
cargo test --locked -p modsec --test default_action_groups default_action_setvar::runtime_default_macros_use_current_transaction_state_for_rules_and_actions -- --exact
cargo test --locked -p modsec --test message_logging rule_messages::late_phase_default_message_projects_to_rules_and_secactions -- --exact
cargo test --locked -p modsec --test phase_diagnostics debug_log_level::level_four_records_phase_two_ordinary_evaluation_only -- --exact
cargo test --locked -p modsec --test extension_regressions phase_call_observer::phase_four_reprocessing_is_opt_in_and_reuses_borrowed_body -- --exact
```

这些是合成本地 Rust 回归，不调用原生 ModSecurity、策略语料、网络流量或审计/日志 sink。`-- --list` 可列出共享测试二进制中的测试。当前测试源码模块位于 `crates/modsec/tests/{message_logging,collection_state,...}/`；历史报告保留其记录时的原始命令和路径。
