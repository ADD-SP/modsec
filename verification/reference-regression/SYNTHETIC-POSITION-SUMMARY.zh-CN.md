# 合成位置汇总

这是仅供本地数据处理的入口，用于比较手工编写的合成位置。它复用现有的 `project_pair` 比较器和报告中的纯汇总函数。保留的准入收据只能证明关联，不能证明生产者已分派或执行。合成结果标记为 `synthetic_data_only`，不得解释为官方兼容性证据。

运行 `python3 -m unittest verification.reference-regression.test_synthetic_aggregation verification.reference-regression.test_inventory_report`，可复现相同、不同和不可用结果以及实测字段总数。KAT 仅使用水果标签。身份、阶段、事务及源索引绑定均失败关闭。缺失或无效观测保持不可用，不会被当作 false。此测试不构成测试套件/阶段覆盖，也不作兼容性声明。

调用方提供的声明必须重复收据中的源身份，并为 native/Rust 两侧提供精确的序号、阶段、事务和阶段列表源索引。合成位置创建时会快照 JSON 类字段值；调用方可变容器不能改写已捕获观察。显式阶段列表支持按索引控制重复阶段；缺失索引或任一侧绑定缺失都会失败关闭。复现命令：

```sh
PYTHONPATH=verification/reference-regression python3 -m unittest verification.reference-regression.test_synthetic_aggregation verification.reference-regression.test_inventory_report
```
