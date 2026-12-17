# 重复执行日志阶段

`Transaction::process_logging` 仅最终确定一次第 5 阶段；重复调用仍保持幂等，以
维持兼容性。宿主若明确需要再次执行第 5 阶段的可观察效果，可在成功完成最终
处理后调用 `Transaction::re_evaluate_logging`。该显式调用会使用事务保留的输入
和状态重新执行匹配规则、追加规则消息，并再次执行诸如 `TX` 更新等动作。它不会
重新开放输入附加、重新计算审计资格或向接收端发送数据。最终审计信息检查和序列化
均为只读观察。

测试
`explicit_logging_re_evaluation_replays_phase_rules_without_reopening_finalization`
使用本地合成水果标签规则并关闭审计，检查匹配消息与计数器增量。既有测试继续
验证重复调用 `process_logging` 的幂等性和规则未匹配时不产生结果。此有限 API
不代表所有可重复阶段、干预、审计路由或传递行为均与原版一致。范围和证据状态见
`verification/gaps/LOGGING-REENTRY-001.md`。
