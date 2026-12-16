# 编译后的规则元数据

`RuleSet::rule_label` 在事务创建之前，从最终编译规则集中读取不可变的声明元数据。显式严重级别与有效严重级别分别保留：`severity` 仅表示规则自身声明，`effective_severity` 包含继承的阶段默认值，`severity_origin` 区分缺失、显式声明和阶段默认值。准确度与成熟度仍为可选声明；运行时消息默认值不会把缺失转换为已声明的零。数据借用自规则集，因此求值路径不会额外复制元数据。这是 Rust API 形状，不代表原生 API 完全一致；保留记录行为另行对照。

回归/证据命令：`cargo test -p modsec --test rule_origin --locked` 及 `cargo test -p modsec --test rule_messages --locked`。origin 测试覆盖真实加载、最终化读取、保留记录、两个阶段、晚声明默认值及两个新事务。原生 v3.0.17 保留记录对照及确切范围见 `verification/gaps/COMPILED-RULE-METADATA-001.md`。
