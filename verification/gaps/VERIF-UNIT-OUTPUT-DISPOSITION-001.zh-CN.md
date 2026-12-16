# VERIF-UNIT-OUTPUT-DISPOSITION-001

- 类别：验证工具契约修正。
- 状态：已实现；仅完成定向本地 KAT；未回放历史观测。
- 发现版本：`573ac7e9d4742f9544e319fa58d7bb81d3fb6be7`。
- 范围：`verification/unit-inventory/project_outcomes.py` 转换结果投影与配对比较。
- 发现：投影将有效转换测量与声明/断言的预期输出绑定。即使两个生产端都提供了绑定源的实测字节，缺少预期时仍可能抑制实际值比较。空预期/输出字节有效，且不同于缺失字节；生产端测量缺失仍不可用。
- 修复：由生产端测量有效性决定实际值是否可比较；单独保留预期适用性 `expected_assertion_valid`，并以 `producer_assertion_valid` 记录适用时生产端断言的一致性。不会将生产端错误或不支持操作重新解释为字节。
- 回归：`test_missing_expectation_keeps_measured_empty_output_comparable` 使用合成空输入/输出、两条完整且绑定源的生产端记录及缺失的预期输出字段；断言两个实际值可比较相等，同时明确保留断言适用性。
- 验证：`python3 -m unittest verification.unit-inventory.test_paired_report` 通过（18 项）。此前定向 `test_paired_report` 与 `test_fruit_operator_batch` 首次因测试作者编写的 KeyError 失败，修正后重跑 `test_paired_report` 通过。更改前的独立较广测试：paired report、fruit operator batch、paired transforms 共 44 项通过，属于更改前源码版本。以上 Python 测试不代表原生工具或 Rust 构建通过。
- 限制：未运行完整 runner、语料、历史数据回放或清单刷新；不作兼容性结论，不新增转换族。当前测试仅为合成离线测试，覆盖既有适配器契约。
