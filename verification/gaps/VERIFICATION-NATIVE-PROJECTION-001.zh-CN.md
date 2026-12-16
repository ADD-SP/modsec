# VERIFICATION-NATIVE-PROJECTION-001 — 原生端不可靠行被投影为测量值

- 类别：验证故障；发现于 `b213f6c2c7289e83306fc48d6fa5bc30638f6861`。
- 状态：已在 `cac49d4c1ceb82151c59afa7ea5c145f22a8a986` 修复；范围内合成测试和准入重跑通过。保留的 `evidence/original-string-units/paired-results.json` 来自 `modsecurity-unit-test-v1`，并非受影响的原生投影。目前未识别其他由 `fruit_operator_batch.py` 生成的留存历史报告；未归档或来源不明的输出仍属不确定，不能视为已认证。
- 最小输入：三个操作符请求 `id0/input0`、`id1/input1`、`id2/input2`；生产者将首个响应帧重复三次。解码器仅关联第 0 行，并将第 1、2 行标记为 `unreliable-not-run`（ID/输入不匹配），但每个原始帧均含貌似有效的 `MATCH`。
- 修复前：投影重新解析原始 verdict，可能将两个未关联行发布为已测量/通过行。历史影响限于修复前由 `fruit_operator_batch.py` 生成的证据；须按来源识别并重跑，不能假定全部有效或全部无效。
- 根因：原生投影在解码器判定传输/关联不可靠后仍信任原始 verdict；部分错误状态还会抛异常，导致可靠兄弟观测被抑制。
- 修复：仅对已测状态投影解码后的类型化观测；不可用行保留原始响应与错误。有效 true/false 和实际测得的期望失败仍保留测量值。
- 有界重跑（仅本地提供的发布源；归档 SHA-256 为 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`；五文件及 noMatch 文件摘要由预检固定）：
  - `python3 -m unittest verification/unit-inventory/test_fruit_operator_batch.py` — 15 项通过；覆盖精确合成输入及实际组件投影。
  - `python3 -m unittest verification/unit-inventory/test_admit_string_units.py` — 3 项通过；五个未变文件/28 个位置均准入，28 项均报告为配对且可断言。
  - `python3 -m unittest verification/unit-inventory/test_admit_no_match.py` — 5 项通过；三个未变位置均准入，3 项均报告为配对且可断言。
- 准入断言检查原始生产者身份与结果，并确保不可用行不计入配对。合成投影 KAT 输入模拟解码器输出的 `unreliable-not-run` 且含貌似有效原始 verdict 的行，检查其保留不可用状态、原始字节/错误；同时保留已测量的 false 结果及其期望不一致作为实际测量失败。上述重跑亦覆盖既有预检/拒绝控制。
- 范围：解码器至配对账本合成 KAT；不运行任意场景，也不声称覆盖官方测试集。
