# VERIF-UNIT-TRANSFORM-ASSERTABILITY-001

- 类别：验证账目缺陷。
- 状态：已实现；仅运行定向合成回归；未重放历史数据。
- 发现版本：集成主线 `7670c7976f65dc0c1ff95e026c3526c90822d071`，公开 #945 评论 `7780045106`。
- 范围：`verification/unit-inventory/project_outcomes.py` 中转换源预期分母及配对报告投影。
- 现象：`expected_assertion_valid` 错将生产端回显元数据的一致性当作源预期可断言性。忠实观测会改变声明分母（2→8；源预期缺失的最小例从 0→1），但源声明并未改变。
- 修复：仅依据已捕获的源用例计算源断言适用性；生产端回显断言一致性独立记录为 `producer_assertion_valid`。认证后的实际输出仍单独测量并可比较。Operator 投影及其测量/断言账目未改变。
- 回归：手写合成水果数据，在 `declaration_view` 中比较观测前后缺失及畸形源预期，并通过 `paired_report.report` 验证 native/Rust 双流装配；断言可断言预期分母稳定为零、每侧两条测量有效、实际值保留且比较相等。
- 复现：`python3 -m unittest verification.unit-inventory.test_project_outcomes verification.unit-inventory.test_paired_report -q`。
- 失效证据：修复前转换 `expected_assertion_valid` 分母摘要（包括报告的 2→8 和最小例 0→1）；重新计算后方可复用。仅此账目修复不使历史实际字节比较失效。
- 限制：仅合成数据；未发现或读取官方夹具/语料，无生产端进程、真实引擎、外部流量；不构成兼容性结论、套件/阶段积分或验收声明。
