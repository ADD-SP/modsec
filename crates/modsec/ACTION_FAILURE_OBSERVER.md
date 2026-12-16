# Custom Action failure observation

The synchronous, opt-in `Observer::on_action_failure` callback attributes a typed custom Action error to its transaction, phase, and top-level rule ID. Attach an observer with `Rules::with_phase_observer`. Existing `Observer` implementations remain valid because the hook has a default no-op. The hook does not replace rule or phase events, change the returned error/source chain, or run for a successful action or a rule miss. Observer callback panics are contained. This increment covers ordinary top-level custom Actions only; it does not report condition failures or chain-link attribution.

# 自定义 Action 失败观察

同步且可选的 `Observer::on_action_failure` 回调会将有类型的自定义 Action 错误关联到事务、阶段和顶层规则 ID。使用 `Rules::with_phase_observer` 附加观察器。该钩子提供默认空实现，因此现有 `Observer` 实现仍然有效。钩子不会替代规则或阶段事件，不会改变返回错误及其来源链；成功动作或规则未匹配时不会触发。观察器回调 panic 会被隔离。本次增量仅覆盖普通顶层自定义 Action，不报告条件失败或链式规则子项归属。
