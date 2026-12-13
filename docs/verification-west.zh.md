# West 批量观测比较器

`verification/west/comparator.py` 是仅依赖标准库、离线运行的比较器，供适配器比较两个本地实现的观测记录。它不会加载规则、调用引擎或生成流量，也不证明参考实现正确。除经批准的本地测试夹具外，仅使用无害合成数据。

## 输入约定（版本 1）

输入为一个 UTF-8 JSON 对象（或使用 `--jsonl` 的 JSON Lines），示例：

```json
{
  "schema_version": 1,
  "case_id": "fixture-001",
  "reference": {"load": {"accepted": false, "rejection_reasons": [{"category": "syntax"}]}, "transactions": []},
  "candidate": {"load": {"accepted": false, "rejection_reasons": [{"category": "syntax"}]}, "transactions": []}
}
```

每端必须包含布尔值 `load.accepted` 和有序数组 `transactions`（明确没有事务时使用 `[]`）。规则加载被拒绝时必须提供非空 `rejection_reasons` 数组；每项必须是包含非空稳定语义 `category` 或 `code` 的对象，而不是引擎特有措辞。空数组或格式错误的原因证据只能判为待定，不能判为兼容。每个事务包含非空且该端唯一的 `transaction_id`、恰好列出全部必需类别的 `coverage` 数组，以及包含所有类别的 `observations` 对象。必需类别为 `lifecycle`、`rules`、`variables`、`effects`、`intervention`、`logs` 和 `persistent_state`。若某类没有事件/值，使用空值明确表示，不得省略类别。`coverage` 只是适配器的声明，不能证明捕获真实完整，仍需独立审查适配器。保留事务及效果的执行顺序，不得因认为结果相同而省略数据。schema 版本必须为整数（不能是 JSON `true`）。

工具递归精确比较输入值；数组顺序有意义。工具不规范化时间、随机 ID 或地址。若适配器确需规范化，必须保留原始记录，并在调用工具前执行有文档说明且不改变语义的规范化；不得合并事务标识或抹去时间间隔/顺序。报告始终在 `raw` 中嵌入未经修改的输入。状态为 `compatible`、`different` 或 `inconclusive`；缺少或格式错误的必需数据只能判为待定，不能算通过。`different` 报告指出差异路径。JSON 解析错误由 CLI 显示。

## 运行

```sh
python3 verification/west/comparator.py paired.json
python3 verification/west/comparator.py --jsonl batches.jsonl -o report.jsonl
python3 -m unittest discover -s verification/west -v
```

这是首个独立比较器，并非已独立审查/批准的正式验证工具。它不生成规则、不缩减反例、不调用 ModSecurity，也不满足 §5.5–5.7 的随机验证要求。适配器、规范化策略、适配器完整性证明、跨事务状态生命周期以及独立工具审查均留待后续完成。
