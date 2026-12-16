# 合成位置汇总

这是仅供本地数据处理的入口，用于比较手工编写的合成位置。它复用现有的 `project_pair` 比较器和报告中的纯汇总函数。保留的准入收据只能证明关联，不能证明生产者已分派或执行。合成结果标记为 `synthetic_data_only`，不得解释为官方兼容性证据。

运行 `python3 -m unittest verification.reference-regression.test_synthetic_aggregation verification.reference-regression.test_inventory_report`，可复现相同、不同和不可用结果以及实测字段总数。KAT 仅使用水果标签。身份、阶段、事务及源索引绑定均失败关闭。缺失或无效观测保持不可用，不会被当作 false。此测试不构成测试套件/阶段覆盖，也不作兼容性声明。
