# VERIF-PAIRED-UNIT-TRANSPORT-001 — 旧版配对 UNIT 传输

- **类别/状态：** 验证故障；#718 中已实施有限消费者修复，独立审查待完成。
- **发现版本：** 旧行为见 `b611a4c4d982cb79327cae7d629303768c7500c7`；T-1330 / PR #718 修复起点为 `124f9df5a472aeb473e128c59f2ab44dea6c5602`。
- **影响范围：** 仅 `verification/unit-inventory/run_paired_smoke.py` 对 native 响应的解释及其配对 smoke 回归测试。native 生产器、`fruit_operator_batch.py`、公共引擎及 #643 路径不受影响。
- **原始证据：** 对普通合成 `contains` 批次，native UNIT 生产器输出四个制表符分隔字段：请求 ID、回显输入十六进制、`MATCH`/`NO_MATCH` 和空负载。发现版本的旧消费者按两字段响应解析，最终报 `RuntimeError: native producer observation unavailable`。这是适配器/传输故障，不是引擎差异；旧结果不可用，不得计为比较。从仓库根目录运行 `python3 verification/unit-inventory/run_paired_smoke.py --output-dir /tmp/paired-unit-transport` 可复现。
- **修复与回归：** 仅在校验字段总数、请求 ID 顺序、绑定的来源/序号/摘要、有效输入回显及末尾空负载后，消费既有四列格式。格式错误仍记为适配器故障；有效观测与预期断言分别处理。永久内存 KAT 验证预期为 false 的有效 `MATCH` 被视为测得的不一致，而回显输入不匹配会触发适配器校验失败。原有进程/框架失败测试保留。
- **检查：** `python3 -m unittest -v verification/unit-inventory/test_paired_smoke_failures.py` 与 `python3 verification/unit-inventory/run_paired_smoke.py --output-dir /tmp/paired-unit-transport`（准确结果记于 PR/检查点）。
- **局限：** 仅限既有两个合成 `contains` 用例，不涉及语料或新增输入。本记录独立于 `VERIF-UNIT-REPLAY-FRAMING.md`、`fruit_operator_batch.py` 证据路径及 #643。先前 native 观测不可用的配对证据仍不可用/无效；不改变任何既有引擎结果。
