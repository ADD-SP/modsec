# 当前规则成员选择

目标变量 RULE:severity 和 RULE:logdata 只选择当前正在求值规则的有效元数据。severity 以原生数字级别返回（Emergency 0 至 Debug 7）；数字 severity 保留原值。RULE:logdata 在求值时针对当前事务展开配置值中的 TX 宏；缺失的 TX 引用展开为空值。元数据不存在时不产生候选值。显式空 logdata:'' 仍在加载时被拒绝。RULE:id 和 RULE:msg 行为不变。

在已完成的规则链中，普通子规则也能选择仅由起始规则声明并继承的元数据。子规则显式声明时仍优先选择自己的元数据；保留消息仍遵循现有归属语义。本支持不扩展默认动作元数据或其他宏上下文。

可运行以下回归：
cargo test -p modsec --test message_logging --locked
cargo test -p modsec --test message_logging --locked rule_messages::rule_severity_and_logdata_are_current_rule_members_only -- --exact

回归仅使用合成水果值及事务内存状态。
