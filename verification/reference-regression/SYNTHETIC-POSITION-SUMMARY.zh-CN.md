# 合成位置汇总 KAT 修正

合成包装器现在会按每侧显式绑定校验非负 `source_index`，但不会把它当作 Python 列表偏移。包装器仅按声明的 `(stage, transaction)` 身份选择唯一阶段，再以投影器的唯一身份模式调用 `stage_projection.project_pair`。阶段缺失或重复、绑定不匹配及格式错误的记录仍会被拒绝或标为不可用；不会根据顺序推断。断言与实测字段仍分别处理。

仅用手工编写的惰性数据复现（不读取夹具/语料、不调用生产者、引擎或进程）：

```sh
cd verification/reference-regression
python3 -m unittest test_synthetic_aggregation.py test_stage_projection.py
```

KAT 使用 `fruit/apple`、合成状态标签 `apple`/`banana`、不同显式来源索引（0 和 1）及无关附加阶段，覆盖真实包装器→投影器→汇总路径、相等/不同测量、身份/绑定/来源索引控制及断言与实测分离。仅为数据处理，不构成兼容性或执行证据。实现检出版本结果：包装器 8 项及既有投影器测试均通过。
