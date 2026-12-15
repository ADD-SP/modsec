# 规则引擎模式

`Engine::load` 遵循 ModSecurity 3.0.17 的规则加载默认行为：组合规则流中
未出现 `SecRuleEngine` 时，规则以 DetectionOnly 模式执行。匹配规则、TX
变更和消息仍可观察，但不会执行阻断等干预动作。需要阻断时请显式声明
`SecRuleEngine On`；`Off` 会跳过规则求值。重复声明时，最后一条决定有效模式。

回归测试 `omitted_engine_mode_defaults_to_detection_only_and_keeps_effects_scoped`
覆盖省略与显式 On、后续规则读取 TX 写入、状态码、保留消息及新的未匹配事务。
配对的原生 v3.0.17 探测记录于
`verification/gaps/SECRULE-ENGINE-OMITTED-001.md`。

宿主可通过 `Transaction::rule_engine_mode()` 只读检查事务自身当前有效设置，
返回强类型 `RuleEngineMode`，创建事务时及各阶段处理后均可读取。该值是事务
当前实际值，而非仅共享规则集配置。回归
`host_readback_reports_transaction_owned_startup_mode_across_phases` 使用合成水果
事务交错比较显式 DetectionOnly 与省略设置的对照，在阶段 1 和阶段 2 检查读回，
并验证保留的消息仍彼此隔离。
