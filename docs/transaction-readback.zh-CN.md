# 事务只读回读

`Transaction::readback` 同步读取显式选择的 `TX`、`ARGS`、`ARGS_GET`、`ARGS_POST` 或 `REQUEST_HEADERS`，不会运行阶段或修改事务。不支持的选择器返回 `TransactionReadError`；来源不存在时返回 `None`，来源存在但没有匹配项时返回 `Some(vec![])`。按名称查询但没有匹配键也返回 `Some(vec![])`。值保留字节、集合顺序和重复项；键保留原始字节。名称采用 ASCII 不区分大小写匹配。

URI 查询解析由正常的请求头阶段处理执行，而不是由回读触发。该阶段之后，`ARGS_GET` 和合并的 `ARGS` 会提供已解析的 URI 查询参数（包括空值和重复项）。阶段执行前，回读不会解析 URI；显式由宿主提供的参数来源仍可读取。显式宿主查询参数优先于 URI 解析。`ARGS_POST` 和合并的 `ARGS` 仅在请求体阶段处理受支持的正文后才包含正文参数；回读不会触发解析。事务生命周期内继续借用宿主请求。标量 TX 便捷读取 `tx_get` 保持不变。

当前 API 仅公开所列集合选择器，不是完整的 ModSecurity 变量目录，也不公开标量别名。尤其是，缺少键对应的 `Some(vec![])` 不应视为原生引擎对内部变量存储的保证。`verification/gaps/READBACK-QUERY-001.md` 记录的原生对照确认了谓词/宿主决策，但未确认原生对空值、缺失项或重复选择器的原始回读值。

对于 `SecParseXmlIntoArgs On` 或 `OnlyArgs` 选中的 XML 请求体，phase 2 后解析出的 XML 叶节点参数由事务持有，并参与合并的 `ARGS`/`ARGS_NAMES`，而不属于 `ARGS_POST`。后续普通阶段复用同一投影，不会重新解析请求体。宿主 `Transaction::readback` 可读取合并的 `ARGS` 值（包括 phase 5 之后）；此来源的 `ARGS_POST` 为空。`OnlyArgs` 单独控制 XML 选择器的可见性。当前实现支持 XML 解析器文档所述的叶节点值。**已测但尚未修复的兼容差异：**原生参考实测可在 phase 5 匹配 XML 派生的 `ARGS` 规则，而 Rust 当前不匹配。本次仅覆盖投影和宿主读取，不声称支持 phase-5 规则分派。原始配对证据及复现方法见 [XML-ARGS-STAGES-001](../verification/gaps/XML-ARGS-STAGES-001.md)。
