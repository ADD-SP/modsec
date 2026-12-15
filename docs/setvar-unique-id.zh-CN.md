# setvar 中由宿主提供的 UNIQUE_ID

普通 `SecRule` 和 `SecAction` 的 TX setvar 右值现在可将 `%{UNIQUE_ID}`
展开为请求中由宿主提供的唯一 ID。展开保留原始字节（包括显式提供的空值）；
未提供时仍报告变量缺失错误。不生成合成 ID；此公开 ID 与内部 Observer/事务令牌
相互独立。每次动作均从当前请求读取该值，因此复用规则不会保留前一事务的值。

回归测试使用字面量包围 ID，并在后续规则中验证 TX 赋值；还覆盖此前 TX 宏、空值、
缺失值，以及两个共享已编译规则集的连续事务。此切片尚无 v3.0.17 公共 API 对照，
不声称缺失 ID 行为兼容。

原生 v3.0.17 对照证据见 artifact `2c09911a-6491-499a-ba2b-07eb7267390d`。
测试先初始化事务（`processConnection`、URI、请求头/体），再交错处理 apple/pear
事务。原生实现对省略的构造参数生成各自非空 ID；显式空值仍为空。UNIQUE_ID、TX
赋值及保留错误日志的归属均与各自事务一致。若省略 `processConnection`，两阶段规则读取
在所有构造模式下均为空，即使保留日志尾部可能含有 ID。Rust 默认行为有意不变：省略仍为
缺失变量错误，显式空值仍为空。宿主可用 `Request::with_effective_unique_id` 选择有效 ID；
该值按借用、按字节保留，且不改变 `Request::unique_id()`（原始宿主值）。事务的
`unique_id()` 及规则/宏读取有效值。Rust 不合成回退值，包括宿主报错后。结论仅适用于测量的
已初始化本地请求路径。
`EffectiveUniqueId::prepare()` 可选择生成进程内拥有的关联标签；请保持其生命周期，
并将 `as_bytes()` 借用传给 `with_effective_unique_id`。它仅用于事务关联，不是秘密，
也不保证全局唯一。

## 事务拥有的宿主关联值

`RuleSet::transaction_with_correlation(request)` 是新增的便捷接口：请求未
提供有效标签时，为事务分配进程内单调递增且由事务拥有的标签。可通过
`correlation_id()` 读取；旧的原始 `unique_id()` 仍返回 `None`。显式标签
（包括空标签）及有效覆盖优先级保持不变。标签在交错事务中保持隔离，且
不借用调用方缓冲区；分配空间耗尽会返回 `EffectiveUniqueIdError`。此首版
在此显式选择的路径中，普通 `UNIQUE_ID` 变量/宏读取、TX 展开及保留规则文本
均使用同一生成标签。原始请求 `unique_id()` 仍缺失；普通事务创建路径不生成回退值。
标签仅用于普通本地关联，不是秘密、
认证、会话或跟踪值。回归测试为 `transaction_correlation`（按 §5.5 后续跟踪）。
