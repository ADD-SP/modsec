# 阶段默认消息的位置兼容性

原版 ModSecurity v3.0.17 会将阶段默认 `msg` 保留给声明在默认项之前或之后的普通显式阶段 SecRule 和 SecAction；显式消息优先。Rust 此前在解析语句时继承，SecAction 也缺少完整元数据投影。本修复在编译完成后投影最终阶段元数据，仅在没有显式消息时应用。不改变转换、调度、日志策略、模式或目标行为。

## 原始用例与控制

区分用例：先声明显式阶段 1 的规则和 SecAction，再声明 `SecDefaultAction "phase:1,pass,msg:'default apple'"`；两者应保留 `default apple`。反转声明顺序；加入显式 `own pear`（应优先）、阶段 2 默认项（不得应用）及无默认项控制（不得产生消息）。使用无害固定水果标签和新事务。

原生证据：已安装的未修改 v3.0.17，21 个夹具 × 3 个新事务，全部接受。前后声明的规则均继承 apple；显式 pear 优先。没有匹配默认项时，缺省消息的 SecAction 不保留记录。证据制品 ffdee1dc-6916-44a2-a82c-c20b3afc006b，归档 SHA-256 677883aa4cff41adcfdc9180db06619ec01c20d1554802fece46f745dbd1fea1。

回归：`cargo test --locked -p modsec --test message_logging rule_messages::late_phase_default_message_projects_to_rules_and_secactions -- --exact`。该新增测试尚未在原生实现运行，保留此局限。
