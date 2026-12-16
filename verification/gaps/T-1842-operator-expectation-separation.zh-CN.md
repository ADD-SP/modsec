# T-1842：操作符测量与期望值分离

状态：本范围内的验证 KAT 已实现；等待独立审查。类别：验证故障。

## 复现与证据

运行 `python3 -m unittest verification/unit-inventory/test_fruit_operator_batch.py`，通过现有发现绑定器、Rust 组件响应适配器（使用惰性合成协议字节）、结果投影器及配对报告 API，处理临时合成 `streq` 声明。正、负返回值均保留为测量结果；缺失及非整数 `ret` 期望值明确标记为不可断言。此类断言为不可用，绝不会通过。该 KAT 不执行任一生产者进程或引擎，也不声称与上游行为兼容。

同一测试还会在适配后修改 Rust 行的源摘要，再将两侧结果交给真实配对报告器。投影器将该行标为不可靠，配对结果不可用（而非已比较），配对计数仍为零。因此此元数据变异不能制造通过的配对断言。

证据局限：惰性结果仅验证适配、投影和报告处理，不证明操作符实现正确、原生生产者行为、进程帧处理或上游测试覆盖。未计入测试套件得分。此单一源摘要变异不证明所有伪造的类别/证明或错误分类都会被拒绝，也不涉及真实进程解码。

## 回归：无效期望值分类一致

在 `70c33aca1c62e2450376239c4175f196943afb9d`，inventory 将布尔/字符串 `ret` 分类为 `unsupported`，而 replay 分类为 `malformed`；无效数字/容器原本均为 `malformed`。这是验证报告不一致，不是引擎行为结论。Replay 现在使用相同状态词汇（`missing`、`null`、`declared`、`unsupported`、`malformed`），并保留原始 `expected_raw`；unsupported/malformed 值不能形成断言。完整 decoder/main 到 paired-report 路径的合成覆盖仍限于内存桩；外部生产器、真实进程执行及生产器输出的 paired report 未验证。不计入测试套件得分。
