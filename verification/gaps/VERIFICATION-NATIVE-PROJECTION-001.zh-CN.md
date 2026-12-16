# VERIFICATION-NATIVE-PROJECTION-001 — 原生端不可靠行被投影为测量值

- 类别：验证故障；发现于 `b213f6c2c7289e83306fc48d6fa5bc30638f6861`。
- 状态：投影故障已在 `b115292cffcdd627b8f00842fbe4db368fe9f1a6` 修复；范围内合成检查通过。历史排除**尚未确立**。`fruit_operator_batch` 通过 `paired_report.PRODUCERS['native']` 使用相同的 `modsecurity-unit-test-v1` 标签（#813 后续评论 7758951458），故不能仅凭生产者名称排除原始或修正后的留存报告。现有证据无法确认哪些具体历史行使用受影响投影；这些历史记录应标为可靠范围之外，但不能一概判为无效。原始/来源记录仍可用于重新验证。
- 最小输入：三个操作符请求 `id0/input0`、`id1/input1`、`id2/input2`；生产者将首个响应帧重复三次。解码器仅关联第 0 行，并将第 1、2 行标记为 `unreliable-not-run`（ID/输入不匹配），但每个原始帧均含貌似有效的 `MATCH`。
- 修复前：投影重新解析原始 verdict，可能将两个未关联行发布为已测量/通过行。历史影响限于修复前由 `fruit_operator_batch.py` 生成的证据；须按来源识别并重跑，不能假定全部有效或全部无效。
- 根因：原生投影在解码器判定传输/关联不可靠后仍信任原始 verdict；部分错误状态还会抛异常，导致可靠兄弟观测被抑制。
- 后续根因：缺行/数量错误和未终止帧会令 `raw_observation=None`；投影无条件调用 `.split()`，导致整份报告中止。已移除该无用解析；若解码结果漏掉请求身份，投影会依原始输入和身份生成明确的不可用行；额外身份仍会失败关闭。
- 修复：仅对已测状态投影解码后的类型化观测；不可用行保留原始响应与错误。有效 true/false 和实际测得的期望失败仍保留测量值。
- 有界重跑（仅本地提供的发布源；归档 SHA-256 为 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`；五文件及 noMatch 文件摘要由预检固定）：
  - `python3 -m unittest verification/unit-inventory/test_fruit_operator_batch.py` — 15 项通过；覆盖精确合成输入及实际组件投影。
  - `python3 -m unittest verification/unit-inventory/test_admit_string_units.py` — 3 项通过；五个未变文件/28 个位置均准入，28 项均报告为配对且可断言。
  - `python3 -m unittest verification/unit-inventory/test_admit_no_match.py` — 5 项通过；三个未变位置均准入，3 项均报告为配对且可断言。
- 准入断言检查原始生产者身份与结果，并确保不可用行不计入配对。合成投影 KAT 输入模拟解码器输出的 `unreliable-not-run` 且含貌似有效原始 verdict 的行，检查其保留不可用状态、原始字节/错误；同时保留已测量的 false 结果及其期望不一致作为实际测量失败。上述重跑亦覆盖既有预检/拒绝控制。
- 复现：`python3 -m unittest verification/unit-inventory/test_fruit_operator_batch.py` 覆盖实际解码器→投影→配对报告，包括重复帧、漏身份及不可靠的 `None` 原始证据。已集成结果：[PR #819](https://github.com/ADD-SP/modsec/pull/819) 纳入了解码器/投影/配对账本增量。重复首帧 KAT 中，重复响应身份存在歧义，因此**没有任何行（包括首行）是可靠测量**；所有行均不可用并保留原始帧。此情形不同于“身份唯一的完整兄弟行 + 缺失或截断行”：完整兄弟行仍可测量，仅不可用行不计。合成缺失/截断 KAT 保留完整兄弟行结果，并在不可用行保存精确收到的批次字节（包括非 UTF-8 尾字节）。不声称进行了更广泛 runner 执行。
- 范围与限制：无法恢复确切生产路径的历史汇总数据均不在可靠范围内；不推断大规模失效或历史认证。宣称刷新范围前，仅对未变字节执行已审查的有界准入重跑。不运行任意场景、语料发现、其他官方执行、网络或安全测试。
