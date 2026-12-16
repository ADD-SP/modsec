# VERIF-UNIT-DISCOVERY-IDENTITY-001

- **类别/状态：** 验证故障；已实现修正，仍待独立集成与审查。
- **影响范围：** 仅限固定的五文件原始字符串操作符准入，以及依赖其合成五案例发现结果的报告。不否定通用合成适配器 KAT，也不表示引擎存在差异。
- **原始证据：** `verification/unit-inventory/evidence/original-string-units/paired-results.json` 是不可变历史证据，不得覆盖。公开合并后发现 #7755353295（PR #753，源版本 `b7e047e13b991b3a2ce7bfc8d1311fcb5025547c`）指出合成发现根目录/版本、一个不可枚举根，以及 28 个声明位置虽有 28 个配对结果却被标为 `missing`。在修正并独立集成前，该范围不得用于原始五个物理文件的结论。
- **原因：** 准入流程把原始文件快照交给通用合成夹具助手；助手将快照写入临时合成根并标记合成版本。另一个问题是 `extract.extract()` 被要求枚举原始父目录，但发现报告没有区分成功发现的声明与观测可用性；报告层把投影的 `missing` 状态复制为发现处置。配对数独立按比较结果统计为 28，无法消除台账矛盾。
- **修正：** 窄范围准入现在核验官方归档摘要和精确纳入文件内容，并让共享提取器以真实父源目录及仅五个准入相对路径运行。两个生产器及重复校验均使用这些精确身份和字节。台账分别记录 `discovery_disposition`、配对 `disposition` 和 `expectation_availability`；缺失的兄弟观测仍为未配对，绝不冒充比较。保留原报告，新增修正证据与其并存。
- **验证边界：** 仅准入已批准的五个纯 ASCII 操作符文件（28 个位置）并运行实际 native/Rust 组件观测。不新增源文件、不发送流量、不运行安全场景、不改引擎、不宣称官方信用。这不是独立集成验证，不能关闭本差距。
- **复现：** `python3 -m unittest verification/unit-inventory/test_admit_string_units.py verification/unit-inventory/test_fruit_operator_batch.py verification/unit-inventory/test_fruit_batch_ledger.py verification/unit-inventory/test_paired_report.py verification/unit-inventory/test_extract.py`。
- **§5.5 处理：** 保留历史错误范围报告及本记录；修正经审查并集成后，独立验证者须在精确集成 SHA 核验受影响范围。在记录独立结论和永久回归前保持开放。
