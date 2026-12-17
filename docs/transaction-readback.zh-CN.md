# 事务只读回读

`Transaction::readback` 同步读取显式选择的值，不会运行阶段或修改事务。支持的选择器包括 `TX`、`ARGS`、`ARGS_GET`、`ARGS_POST`、`REQUEST_METHOD`、`REQUEST_PROTOCOL`、`REQUEST_URI`、`REQUEST_URI_RAW`、`QUERY_STRING`、`REQUEST_HEADERS`、`RESPONSE_HEADERS`、`RESPONSE_HEADERS_NAMES`、`RESPONSE_STATUS` 和 `RESPONSE_PROTOCOL`。不支持的选择器返回 `TransactionReadError`；来源缺失或尚不可用时返回 `None`，可用但无匹配项时返回 `Some(vec![])`。值保留原始字节、顺序和重复项；键保留原始字节。名称采用 ASCII 不区分大小写匹配。

标量选择器 `RESPONSE_STATUS` 和 `RESPONSE_PROTOCOL` 在对应响应字段存在时各返回一个无键值，否则返回 `None`。状态码为十进制 ASCII（例如 `201`）；协议以原始字节借用返回，不进行 UTF-8 转换；已提供的空协议与不可用协议不同。它们依据事务收到的响应字段提供给宿主读取，不要求先运行响应阶段。这是 Rust 宿主 API 的契约说明，并不声称原生库提供等价的 Rust 宿主回读 API。此 API 不接受 `STATUS` 或 `STATUS_LINE` 别名。

响应头附加到事务后即可读取响应头集合，即使尚未执行 phase 3；读取本身不会执行或发布该阶段。`RESPONSE_HEADERS` 返回原始值，并以原始名称作为条目 key；`RESPONSE_HEADERS_NAMES` 返回原始名称作为值和 key。空值、重复字段及原始字节均保留。此宿主 API 表示调用方提供的集合，不定义 evaluator 候选顺序；keyed/unkeyed evaluator 顺序未更改，并与 #808 keyed 及 T1567 unkeyed 行为区分。

T-1558 原版 native count/value 观测见 `verification/gaps/evidence/t1558-native/`；使用普通 `pass,log` 规则和 native 公共集合读取器，并不存在等价的 native Rust-host API。README 记录源码、版本、命令及限制。数据仅为合成水果标签，不涉及干预或流量。

URI 查询解析由正常的请求头阶段处理执行，而不是由回读触发。该阶段之后，`ARGS_GET` 和合并的 `ARGS` 会提供已解析的 URI 查询参数（包括空值和重复项）。阶段执行前，回读不会解析 URI；显式由宿主提供的参数来源仍可读取。显式宿主查询参数优先于 URI 解析。`ARGS_POST` 和合并的 `ARGS` 仅在请求体阶段处理受支持的正文后才包含正文参数；回读不会触发解析。事务生命周期内继续借用宿主请求。标量 TX 便捷读取 `tx_get` 保持不变。

当前 API 仅公开所列选择器，不是完整的 ModSecurity 变量目录。尤其是，缺少键对应的 `Some(vec![])` 不应视为原生引擎对内部变量存储的保证。`verification/gaps/READBACK-QUERY-001.md` 记录的原生对照确认了谓词/宿主决策，但未确认原生对空值、缺失项或重复选择器的原始回读值。

对于 `SecParseXmlIntoArgs On` 或 `OnlyArgs` 选中的 XML 请求体，phase 2 后解析出的 XML 叶节点参数由事务持有，并参与合并的 `ARGS`/`ARGS_NAMES`，而不属于 `ARGS_POST`。后续普通阶段复用同一投影，不会重新解析请求体。宿主 `Transaction::readback` 可读取合并的 `ARGS` 值（包括 phase 5 之后）；此来源的 `ARGS_POST` 为空。`OnlyArgs` 单独控制 XML 选择器的可见性。当前实现支持 XML 解析器文档所述的叶节点值。**已测但尚未修复的兼容差异：**原生参考实测可在 phase 5 匹配 XML 派生的 `ARGS` 规则，而 Rust 当前不匹配。本次仅覆盖投影和宿主读取，不声称支持 phase-5 规则分派。原始配对证据及复现方法见 [XML-ARGS-STAGES-001](../verification/gaps/XML-ARGS-STAGES-001.md)。

## 整个事务标签投影

裸选择器 `TX` 将当前已赋值的普通事务标签作为 `VariableValue` 项返回。键为规范化的小写 ASCII 字节，并按规范化键的字典序排列；这是确定性的 Rust 宿主 API 投影，不表示原生内部顺序。值保留精确字节，包括空值和非 UTF-8 值。大小写不敏感的重复赋值会替换已有值。未赋值的事务返回 `Some(vec![])`；`TX:name` 保持原有的无键单值及缺失值行为。该投影只读，不会调用阶段。`tx_get` 保持可用且不变。

当前安全 Rust 宿主 API 没有 TX 标签删除操作。因此，该投影能够区分已赋值的空值与不存在的标签，但无法通过公开 API 创建后再删除陈旧标签；本变更不声称或测试“删除后不存在”的语义。后续阶段赋值及大小写不敏感的覆盖会反映在后续读取中。

回归测试 `whole_tx_readback_projects_all_assigned_labels_as_normalized_keyed_bytes` 覆盖宿主写入、混合大小写覆盖、空值/非 UTF-8 值、后续阶段赋值、键控读取和新事务隔离。初始观察到的缺口：`readback(b"TX")` 返回 `UnsupportedSelector([84, 88])`；稳定的最小复现为在空规则集事务上调用 `readback(b"TX")`。

可执行的 `readback` Rustdoc 示例也演示了整个 TX 的宿主回读和任意字节。`../verification/gaps/TX-WHOLE-READBACK-001.md` 记录了最小初始失败、原生 v3.0.17 公共阶段观察、复现命令及局限；C++ 夹具位于其证据目录。

请求标量选择器 `REQUEST_METHOD`、`REQUEST_PROTOCOL`、`REQUEST_URI`、`REQUEST_URI_RAW` 和 `QUERY_STRING` 使用与规则求值相同的 `RequestVariables` 投影。每个可用标量均为一个无键字节值；缺失协议仍不可用，而现有请求没有查询串时查询串为空。`REQUEST_URI` 使用引擎的语义 URI 投影；`REQUEST_URI_RAW` 和 `QUERY_STRING` 保留源字节。标量选择器不接受 `:name` 限定符。针对已安装的未修改 ModSecurity v3.0.17 构建的普通规则客户端，在记录的合成请求上测得五个标量的规则可见标签一致；这并非原生宿主回读比较（不存在等价的原生 Rust API），且兼容性结论不超出已测输入。范围和证据归档引用见 PR #980 评论 7782605760。

## 删除事务本地标签

`Transaction::tx_remove` 可同步删除本地 `TX` 标签，并以拥有所有权的 `Option<Vec<u8>>` 返回旧字节。`Some(Vec::new())` 表示曾赋值为空字节；`None` 表示此前不存在该标签。名称格式与 `tx_get` 和 `tx_set` 相同：可省略或使用 `TX.` 前缀，且不区分 ASCII 大小写。变更会立即影响本事务后续规则/阶段及 TX 读回，不影响其他事务。此操作不会运行阶段，也不会伪造规则产生的观察事件；它不删除持久集合成员，也不修改请求身份或其他输入。
