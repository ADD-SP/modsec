# 组合来源中的默认动作

`Engine::load_sources_composed` 按阶段组合受支持的 `SecDefaultAction` 转换。在同一来源单元中，每个阶段最多允许一条默认动作；同一阶段的第二条默认动作仍会报错，并关联到对应来源和行。不同阶段的声明可按任意顺序出现。不同单元中的默认动作按单元及声明顺序，在各自阶段内合并。普通 `load_sources` 语义不变。

组合范围仍严格限定为 `phase:1..=5,pass,log` 以及 `t:lowercase`、`t:uppercase`、`t:trim` 或 `t:hexEncode`；不支持的指令或选项仍会报错。规则自身的转换和 `t:none` 重置行为保持不变。

## 回归与证据范围

`crates/modsec/tests/composed_sources.rs::one_unit_composes_distinct_phase_defaults_in_either_order_and_isolates_phases` 检查阶段隔离、两种声明顺序、有序观测以及重复创建的新事务。相关重复项测试继续验证同阶段拒绝。这是有限的合成普通规则回归，不代表全面兼容 v3。公开 v3.0.17 反例是在单一物理来源中声明阶段 2 小写和阶段 3 大写默认动作；公开的成对源码构建证据及有限观测记录于 PR #989 评论 7790278362 和其提交的证据记录中。
