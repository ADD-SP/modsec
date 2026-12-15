# 五条水果用例实测 KAT

仅运行此显式 KAT：

```sh
python3 -m unittest verification/unit-inventory/test_fruit_operator_batch.py
```

该测试仅在 `fruit_batch_ledger.py` 声明的两个源文件中创建五条普通合成用例，经提取器发现账本处理，并保持此临时源目录存活。它对精确的五用例发现调用真实原生 `contains`、`lowercase`/`none` 生产者以及实际 Rust 操作符/转换适配器，再将结果传给 `paired_report.report`。空输入转换也实际运行。KAT 控制覆盖保留身份重排、丢弃/缺失观测、改变输入/观测，以及有意不运行某生产者时必须明确保留转换不可用状态。保留原始发现/源字节和生产者响应；断言结果与实测观测分别记录。此命名 KAT 不调用旧版水果发现命令、默认 CLI、工作区测试套件或实时流量。

原生生产者调用前后都会重新读取已准入源文件，并核对原始字节/摘要及发现清单。负向 KAT 会修改并删除源文件，确认两者均不能被当作有效测量。

生产者路径还支持按文件稀疏投影：选中的用例携带源文件序号，而非压缩后的请求序号。`test_sparse_operator_projection_keeps_original_file_ordinals` 在两条合成操作符用例之间放置一条不支持的 JSON 行，并运行两个组件生产者，检查原始序号和有效输入。旧版按位置索引的流水线仍未改造；此增量范围有限，不涵盖该旧路径。
