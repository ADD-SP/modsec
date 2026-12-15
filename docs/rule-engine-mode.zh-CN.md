# 规则引擎模式

`Engine::load` 遵循 ModSecurity 3.0.17 的规则加载默认行为：组合规则流中未出现 `SecRuleEngine` 时，规则以 DetectionOnly 模式执行。匹配规则、TX 变更和消息仍可观察，但不会执行阻断等干预动作。需要阻断时请显式声明 `SecRuleEngine On`；`Off` 会跳过规则求值。重复声明时，最后一条决定有效模式。

回归测试 `omitted_engine_mode_defaults_to_detection_only_and_keeps_effects_scoped` 覆盖省略与显式 On、TX 写入、状态码、保留消息及新的未匹配事务。配对的原生 v3.0.17 探测记录于 `verification/gaps/SECRULE-ENGINE-OMITTED-001.md`。

`Transaction::rule_engine_mode()` 返回**有效模式**。独立的只读方法 `Transaction::rule_engine_mode_setting()` 返回启动配置来源：显式配置时为 `Explicit(DetectionOnly)`，省略时为 `PropertyNotSet`。省略配置仍采用相同的 DetectionOnly 有效回退；这不表示 Enabled。该配置来源读回不表示引擎覆盖，也不说明选择有效回退的原因。

回归测试 `host_readback_reports_transaction_owned_startup_mode_across_phases` 使用共享的合成水果规则及匹配/不匹配标签，在交错事务中比较显式 DetectionOnly 与省略配置；在阶段 1 和阶段 2 读回配置来源，并检查消息的事务隔离。配对的原生 v3.0.17 公共 getter 观测及其局限记录于 `verification/gaps/ENGINE-MODE-READBACK-001.md`。
