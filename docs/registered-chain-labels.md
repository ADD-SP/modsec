# Registered variables in completed-chain messages

A registered `Variable` may supply scalar `%{NAME}` and keyed `%{NAME:member}` substitutions in the retained `msg` and `logdata` template of an ordinary rule chain. The message remains associated with the starter rule. Chain inheritance chooses the retained template as before, and provider calls occur only when the complete chain matches. A later-link miss produces no message and does not resolve its retained macros. Provider failures and unsupported scalar shapes remain typed transaction errors. Missing values expand to empty bytes; keyed collections select the matching key.

This is deliberately limited to retained ordinary chain messages/logdata. It does not add registered-variable support to assignment RHS, response consumers, built-in chains or tag inheritance multiplicity. Existing non-chain behavior and action assignment order are unchanged.

## 注册变量用于完整匹配链的消息

已注册的 `Variable` 可在普通规则链保留的 `msg` 与 `logdata` 模板中提供标量 `%{NAME}` 和键控 `%{NAME:member}` 替换。消息仍关联到起始规则；链继承仍按既有规则选择保留模板，只有整条链匹配成功后才调用 provider。后续链接未匹配时不会产生消息，也不会解析其保留宏。Provider 故障和不支持的标量形状仍作为带类型的事务错误返回。缺失值展开为空字节；键控集合按键选择。

此功能仅限普通规则链保留的消息/logdata，不扩展到赋值 RHS、响应消费者、内置链或标签继承多重性。非链行为及动作赋值顺序保持不变。
