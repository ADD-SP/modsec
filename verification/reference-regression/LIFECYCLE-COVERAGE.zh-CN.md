# 生命周期覆盖视图（仅合成数据）

`lifecycle_coverage.view` 是被动的 v1 清单，不是比较结论。它分别保留计划、调用、测量和加载通道，并显式保留缺失、孤立、重复/歧义及格式错误记录。返回码零只是数据；不可用的返回值和省略的观测仍不可用。关联必须使用源路径、文件摘要、原始源数组序号、阶段序号和明确阶段名。

`inventory_report.report(...)` 在 `lifecycle_coverage` 字段中公开同一视图，由保留的 Rust 行生成。该新增报告不改变配对匹配或其结论。端到端 KAT 使用真实的 `run_rust_batch.parse_observation` 解析仅含合成果实名词的桥接文本。库存报告来源校验识别 v2 与 v3 生产者信封；生命周期适配目前仅明确支持 v3，因此 v2 行保留为不支持，不按猜测的架构解释。

报告还通过一个被动桥接器公开 `declaration_lifecycle`，连接 `adapt.py` 文件回执。它按精确相对路径和摘要关联，并将 adapt.py 的一基原始用例序号转换为生产器的零基 `ordinal`（`n -> n-1`）；保留缺失、重复、越界观测及部分文件中的无效兄弟项。无法解码原始数量的文件保持不可用。回执没有阶段计划声明，因此报告阶段计划不可用，不合成零调用、阶段计划、执行或结论。水果标签 KAT：`python3 -m unittest discover -s verification/reference-regression -p 'test_lifecycle_coverage.py' -v`。

`adapt_rust_batch_records` 适配带有 `rust-batch-scope-v3` 标签的保留 `run_rust_batch.py` 行。源身份来自 `path`、`source_file_sha256` 和原始 `ordinal`。适配器根据生产者明确的五阶段有序回放契约生成计划，不依赖用例位置。生产者的 `observation` 是原始桥接结果字符串，解析字段位于 `actual`；因此适配器从 `actual.stages`（而非 `observation.stages`）读取阶段数组，按原始数组索引及明确阶段名绑定。对于 `stage_execution_error`，绑定 `actual.completed` 以及明确命名的 `actual.attempted` 失败阶段。格式错误或不支持的行保留在 `malformed.call`，不会静默丢弃。Rust 类型化阶段结果不是数值返回码测量，因此 measurement 保持缺失。已完成前缀、失败阶段和未观测后缀分别显示。加载证据独立按 `actual.kind` 分类；未知形状不可用。其他生产者版本须有显式适配器。

对 v3.0.17 runner 调度仅作源码检查：`/opt/modsecurity-3.0.17/test/regression/regression.cc` 约 294-318 行显示顺序为请求头、追加并处理请求体、响应头、追加并处理响应体，最后 logging。代码不按用例数组位置决定这些公开调用。公开签名/实现位于 `src/transaction.cc`（`processRequestHeaders`、`processRequestBody`、`processResponseHeaders`、`processResponseBody`、`processLogging`）。这些源码说明调度和 API，不证明某条记录实际发生过调用或返回。本次未读取或执行套件/用例文件。

KAT：`python3 -m unittest discover -s verification/reference-regression -p 'test_lifecycle_coverage.py' -v`。仅合成水果标签记录；不运行夹具、不执行钩子、不证明兼容性，也不宣称官方测试结果。现有比较可靠性门槛未改变。
