# 事务只读回读

`Transaction::readback` 同步读取显式选择的 `TX`、`ARGS`、`ARGS_GET`、`ARGS_POST` 或 `REQUEST_HEADERS`，不会运行阶段或修改事务。无效范围的选择器返回 `TransactionReadError`；受支持但不存在的选择返回 `None`，空集合则为 `Some(vec![])`。值保留字节、集合顺序和重复项；键按原始字节保留。名称采用 ASCII 不区分大小写匹配。

请求体阶段处理受支持的请求体后，`ARGS_POST` 和合并的 `ARGS` 才包含请求体参数。在此之前请求体参数不可见；回读不会触发解析。请求输入支持的选择器在事务生命周期内持续可读。标量 TX 便捷读取 `tx_get` 保持不变。

当前 API 仅公开集合选择器，不覆盖完整 ModSecurity 变量目录或标量别名。集合顺序遵循来源顺序（`ARGS` 中查询参数先于已处理的请求体参数）。
