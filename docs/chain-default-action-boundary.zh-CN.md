# 规则链中的 `SecDefaultAction`

普通 `SecDefaultAction` 声明位于链起始规则和子规则之间时，不会结束待续接的规则链。后续 `SecRule` 仍属于起始规则的组；无需仅为使其成为链成员而插入独立的 `SecAction`。这保留匹配与未匹配行为：只有整条链匹配时才执行链动作。

回归测试使用合成水果标签，并采用兼容性记录 [`CHAIN-DEFAULT-DIRECTIVE-BOUNDARY-001`](../verification/gaps/CHAIN-DEFAULT-DIRECTIVE-BOUNDARY-001.md) 中的原始完整与删减配置。此处仅说明这一狭义行为，不表示所有指令均可出现在规则链中，也不涵盖隐式日志继承。
