# setvar 中由宿主提供的 UNIQUE_ID

普通 `RuleSet::transaction(request)` 不会合成关联标签。普通 `SecRule` 和
`SecAction` 的 TX setvar 右值将 `%{UNIQUE_ID}` 展开为请求中由宿主提供的唯一 ID；
展开保留原始字节（包括显式提供的空值），省略时仍为缺失变量错误。该公开 ID
与内部 Observer/事务令牌相互独立，复用规则不会保留前一事务的值。

新增的显式选择接口 `RuleSet::transaction_with_correlation(request)` 在请求未提供
ID 时，为该事务提供由事务自身拥有的有效标签。在此路径中，普通 `UNIQUE_ID`
变量和宏读取、TX 展开及保留规则文本均使用同一有效标签。原始请求
`unique_id()` 仍为 `None`；生成值由事务的 `correlation_id()` 单独读取。显式标签
（包括空标签）及有效覆盖优先级保持不变。该事务自有标签不借用调用方缓冲区，
且交错事务之间相互隔离。分配耗尽返回 `EffectiveUniqueIdError`。它仅是进程内
普通关联值，不是秘密、认证、Cookie、令牌、跟踪、会话或安全数据。

回归测试以字面量包围 ID，并在后续规则检查 TX 赋值；也覆盖先前 TX 宏、空值、
省略值，以及多个事务共享一个已编译规则集。原生 v3.0.17 对照证据见 artifact
`2c09911a-6491-499a-ba2b-07eb7267390d`：测试初始化事务（`processConnection`、
URI、请求头/体），并交错处理 apple/pear 事务。原生实现对省略的构造参数生成
各自非空 ID；显式空值仍为空。UNIQUE_ID、TX 赋值及保留错误日志归属均与各自
事务一致。若省略 `processConnection`，所有构造模式下两阶段规则读取均为空，
即使保留日志尾部可能含有 ID。该观察仅适用于已测的初始化本地请求路径。普通
Rust 事务路径保持既有的缺失 ID 语义；新增有效值行为需显式选择。

`Request::with_effective_unique_id` 仍支持调用方提供有效覆盖值。该值按借用、按字节
保留，且不改变原始 `Request::unique_id()`（宿主提供值）。`EffectiveUniqueId::prepare()`
可为手动 API 生成拥有所有权的标签；事务自有的选择路径不要求调用方预先生成或
保留缓冲区。回归测试为 `extension_regressions transaction_api_contracts::transaction_correlation::`（§5.5 后续跟踪）。
