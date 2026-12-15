# 五条水果用例实测 KAT

仅运行此显式 KAT：

```sh
python3 -m unittest verification/unit-inventory/test_fruit_operator_batch.py
```

该测试仅创建 `fruit_batch_ledger.py` 声明的五条普通合成用例，经提取器发现账本处理；在实际调用两个生产者期间保持临时源目录存活；分别调用真实原生 `contains`/`lowercase`/`none` 实现和真实 Rust 组件适配器；最后将实际发现结果传给 `paired_report.report`。KAT 包含保留身份的重排、丢弃/缺失观测及改变观测的负向控制。保留原始发现记录/源字节、原生原始响应及 Rust 响应字节；期望值断言与跨组件可观察结果相等性分开记录。此命名 KAT 不调用旧版夹具发现命令、默认 CLI、工作区测试套件或实时流量。

两个生产者调用前后都会重新读取已准入源文件，并核对原始字节/摘要及发现清单。负向 KAT 会修改并删除源文件，确认两者均不能被当作有效测量。
