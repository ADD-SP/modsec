# 合成阶段与断言 KAT

投影仅依据声明的位置和身份关联观测，并将阶段测量与生产者 verdict 分开保存。静态检查 `run_batch.py` 可见 `http_assertion`、`expected_assertions` 和 `assertions` 字段；`run_rust_batch.py` 输出 `expected` 与 `assertions`。适配器原样保留这些断言载荷，不从测量值推导。

在仓库根目录运行：

```sh
python3 -m unittest discover -s verification/reference-regression -p 'test_stage_projection.py'
python3 -m unittest discover -s verification/reference-regression -p 'test_inventory_report.py'
```

测试仅使用合成水果标签。Rust/native 生产者形状的 KAT 检查测量值与预期状态不一致时仍保持两者独立；变异 KAT 修改投影后的断言载荷，确认阶段测量不变。测试不运行生产者、参考引擎或任何夹具语料。
