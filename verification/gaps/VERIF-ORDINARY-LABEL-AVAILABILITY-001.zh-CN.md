# VERIF-ORDINARY-LABEL-AVAILABILITY-001

- 类别：验证工具缺陷
- 状态：修复提案位于 PR #1035；等待独立审查和合并
- 范围：固定 ordinary-label 报告中的实测规则关联与标签通道可用性
- 首次记录版本：`99ee4d2a4c18c14f9e5a295fe93281b1b22edf0b`
- 预期：仅正向提供的观测参与类型化比较；缺失、null、格式错误或不可用标签不得视为实测相等，且实测空账本须与无账本区分。
- 观测：修复前报告路径未完整保留实测规则 ID 和可选标签观测；GET 标签无法区分为实测空账本。后续审查发现，两条标签相同但均无实测 `rule_id` 的消息记录仍可能被判为相等。
- 证据：`verification/reference-regression/ordinary-labels/evidence/t2112-supplied-observation-design.md`；`test_stage_projection.py` 与 `ordinary-labels/test_named_pair.py` 中直接及完整报告合成 KAT。
- 根因：阶段投影未携带选中消息的实测 ID；批处理可选标签字段及其可用性语义未完整贯穿 ordinary 报告路径。
- 修复：PR #1035 携带实测 ID/可选通道，区分不可用与空值，并保留同级 GET 观测。完整消息记录缺少实测规则关联时判为无效/不可用，而非相等。测试覆盖 ID 缺失或变化、顺序/重复项变化、null/缺失/格式错误/不可用通道、兄弟隔离和摘要覆盖率。
- 边界：仅固定内存合成观测。不计引擎/原生执行、语料、套件、兼容性或准入验证。
- 独立验证：待完成。
