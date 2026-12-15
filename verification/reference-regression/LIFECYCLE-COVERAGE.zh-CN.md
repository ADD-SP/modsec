# 生命周期覆盖视图（仅合成数据）

`lifecycle_coverage.view` 是被动的 v1 清单，不是比较结论。它分别保留计划、调用、测量和加载通道，并显式保留缺失、孤立、重复/歧义及格式错误记录。返回码零只是数据；不可用的返回值和省略的观测仍不可用。关联必须使用源路径、文件摘要、原始源数组序号、阶段序号和明确阶段名。

`adapt_rust_batch_records` 适配保留的 `run_rust_batch.py` 生产者模式 `rust-batch-scope-v3`：源身份来自 `path`、`source_file_sha256` 和 `ordinal`；阶段记录只来自 `observation.phase_calls`，每项明确包含阶段名、`state` 和 `return_code_availability`。该模式只记录调用，没有独立计划，因此适配器不伪造计划记录。仅在明确标记 `available` 且字段存在时才输出测量返回值。加载证据根据独立的 `actual.kind` 分类，未知形状保持不可用。其他生产者版本须有显式适配器。

对 v3.0.17 runner 调度仅作源码检查：`/opt/modsecurity-3.0.17/test/regression/regression.cc` 约 294-318 行显示顺序为请求头、追加并处理请求体、响应头、追加并处理响应体，最后 logging。代码不按用例数组位置决定这些公开调用。公开签名/实现位于 `src/transaction.cc`（`processRequestHeaders`、`processRequestBody`、`processResponseHeaders`、`processResponseBody`、`processLogging`）。这些源码说明调度和 API，不证明某条记录实际发生过调用或返回。本次未读取或执行套件/用例文件。

KAT：`python3 -m unittest discover -s verification/reference-regression -p 'test_lifecycle_coverage.py' -v`。仅合成水果标签记录；不运行夹具、不执行钩子、不证明兼容性，也不宣称官方测试结果。现有比较可靠性门槛未改变。
