# 生命周期覆盖视图（仅合成数据）

`lifecycle_coverage.view` 是对已保留记录进行被动、带版本的关联。生产者必须提供
`identity.path`、原始文件 SHA-256、`identity.ordinal`（源数组原始索引）、
`identity.stage_ordinal` 和显式 `stage_name`。它不会从序号推断事务/阶段顺序，
不会比较实现，也不会生成判定。计划、调用和测量观察分开保留；缺失、孤立、重复和
格式错误的记录均明确呈现。返回值 0 只是数据，不代表成功；遗漏的测量不会默认通过。

Rust 阶段桥接器在 `engine_stage.py` 调用生命周期 API；仅按该生产者模式解释其调用行。
Native 公共调度位于 `reference_runner.cpp`；实际阶段返回行在调用点输出，并绑定事务 ID。
v3.0.17 公共包装入口位于
`/opt/modsecurity-3.0.17/src/transaction.cc`（`processRequestHeaders`、
`processRequestBody`、`processResponseHeaders`、`processResponseBody`、
`processLogging`）。Runner 调用策略具有条件：请求体要求非空字节，响应调用要求提供响应数据。
这些公共 API 定义不能证明单个 FTW 用例实际发生了哪些调用；只有 runner 记录可以证明。
源数组身份始终使用生产者保留的原始序号，不得从阶段位置猜测。

KAT：`python3 -m unittest discover -s verification/crs_offline -p 'test_lifecycle_coverage.py' -v`。
仅使用水果标签和构造记录；不读取套件/语料、不执行 runner、不生成比较判定，也不声称兼容性。
此有限视图尚未规范化所有历史生产者输出模式；适配器必须显式映射已保留记录，且不得修改源记录。
