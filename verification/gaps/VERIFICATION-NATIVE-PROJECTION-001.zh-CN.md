# VERIFICATION-NATIVE-PROJECTION-001 — 原生端不可靠行被投影为测量值

- 类别：验证故障；发现于 `b213f6c2c7289e83306fc48d6fa5bc30638f6861`。
- 状态：本变更已修复；合成回归通过。受影响投影生成的历史报告须重新验证，不能追溯视为已认证。
- 最小输入：三个操作符请求 `id0/input0`、`id1/input1`、`id2/input2`；生产者将首个响应帧重复三次。解码器仅关联第 0 行，并将第 1、2 行标记为 `unreliable-not-run`（ID/输入不匹配），但每个原始帧均含貌似有效的 `MATCH`。
- 修复前：投影重新解析原始 verdict，可能将两个未关联行发布为已测量/通过行。历史影响限于修复前由 `fruit_operator_batch.py` 生成的证据；须按来源识别并重跑，不能假定全部有效或全部无效。
- 根因：原生投影在解码器判定传输/关联不可靠后仍信任原始 verdict；部分错误状态还会抛异常，导致可靠兄弟观测被抑制。
- 修复：仅对已测状态投影解码后的类型化观测；不可用行保留原始响应与错误。有效 true/false 和实际测得的期望失败仍保留测量值。
- 复现：`python3 -m unittest verification.unit-inventory.test_fruit_operator_batch`
- 范围：解码器至配对账本合成 KAT；不运行任意场景，也不声称覆盖官方测试集。
