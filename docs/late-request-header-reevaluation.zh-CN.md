# 显式重新求值后置请求头规则

`Transaction::process_request_headers` 保持既有的重复调用幂等契约。若宿主有意模拟原生实现中同一事务后置重新进入 phase 1 的行为，可在 `process_logging` 后调用 `re_evaluate_request_headers_after_logging`。该调用使用相同请求和事务状态再次求值普通 phase-1 规则：动作可更新 TX 变量，匹配规则会追加实际保留的消息记录。这不是新事务、日志 sink 操作或审计日志交付 API。在 phase 1 或 logging 尚未完成时调用会返回强类型状态错误。此显式选项不改变其他阶段生命周期。

回归测试 `explicit_late_request_header_reentry_reuses_transaction_state` 展示匹配的合成水果请求头、TX 计数器变化、保留的消息元数据、默认幂等行为、新事务及状态缺失错误。此有限行为不代表完整兼容 ModSecurity。

成功重新求值后，会依据事务中保留的消息刷新 RelevantOnly 资格，宿主可读取的最终视图可包含新增记录。此刷新仅更新选择/视图，不会向物理 sink 分发审计输出。Audit Off 仍保持未选中。共享 `repeated_logging` 回归测试区分同一事务匹配、资格选择、视图与 sink 交付。
