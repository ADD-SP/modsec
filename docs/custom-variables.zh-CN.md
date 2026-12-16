# 自定义变量

`Variable` 提供者在加载规则前同步注册到 `VariableRegistry`，并实现
`Send + Sync`。`Engine::load_with_variables` 和 `Engine::load_with_config` 在编译时解析已注册目标名称，
并将提供者句柄保存在不可变规则集中。名称仅允许 ASCII 字母数字和下划线，
且不区分大小写；未注册的名称仍会导致加载错误。

标量或无名称序列实现 `resolve`。选择器是规则中的完整字节形式（例如
`FRUIT` 或 `FRUIT:green`）；未知选择器返回 `None`，已知但为空的集合返回
`Some(vec![])`。结果中的每个字节向量都会按顺序独立匹配。带可观察成员键的
集合可实现 `resolve_values`；键和值均可包含任意字节。默认实现会将
`resolve` 的结果包装为无键值。提供者及其内部状态会被多个事务共享；可变状态
须自行同步，不要把请求局部数据存入共享状态。API 使用自有结果，使规则集安全
共享，同时事务仍可借用请求数据。
需要从请求派生值时，可覆盖 `resolve_values_with_request(selector, request)`。
该方法仅在同步求值期间借用当前事务的 `Request`；不得保留该借用，返回值仍须拥有
其数据。默认实现委托给 `resolve_values`，因此兼容现有提供者。此能力可在后续阶段
解析请求相关选择器，无需全局或线程局部传递。输入缺失时应按未知返回 `None`；
输入存在但集合为空时可返回 `Some(vec![])`。

```rust
use modsec::{Engine, Variable, VariableRegistry};
#[derive(Debug)] struct Tenant;
impl Variable for Tenant {
    fn resolve(&self, selector: &[u8]) -> Option<Vec<Vec<u8>>> {
        (selector == b"TENANT").then(|| vec![b"acme".to_vec()])
    }
}
let mut variables = VariableRegistry::new();
variables.register("tenant", Tenant)?;
let rules = Engine.load_with_variables(
    "SecRuleEngine On\nSecRule TENANT \"@streq acme\" \"id:1,phase:1,pass\"",
    &variables,
)?;
# let _ = rules;
# Ok::<(), Box<dyn std::error::Error>>(())
```

通过已配置的 loader，自定义变量可参与规则目标求值；存在 `Request` 时也可进行
请求感知解析。提供者返回自有值序列，此 API 没有引擎施加的变量/成员数量上限。
自定义变量不是事务修改 API：目标更新形式不受支持。计数目标仅支持下文所述的
已注册提供者形式；不支持的形式会在加载时明确失败，不会静默丢弃提供者语义。

带键 `resolve_values` 结果匹配时，`%{MATCHED_VAR_NAME}` 会保留所选成员身份，
格式为规则中的原始选择器、冒号和键字节（例如 `FRUIT:first`）。空键投影为
`FRUIT:`。无键结果（包括默认 `resolve` 适配器返回的值）仍仅使用原有选择器名称。
匹配顺序保持提供者顺序；重复值仍是不同成员，首个成功匹配提供单数匹配上下文。
这是 Rust 扩展 API 合约，不代表与原生自定义提供者行为一致。

提供者可覆盖 `try_resolve_values_with_request`，用
`Err(VariableError::new(source))` 报告运行故障。`Ok(None)` 仍表示未知选择器，
`Ok(Some(vec![]))` 仍表示已知但为空；错误会立即终止求值，并作为
`TransactionError::Variable` 返回，其错误源保留提供者错误。现有的
`resolve_values_with_request` 覆盖仍可通过默认的可失败方法正常工作。新增公开
`TransactionError` 变体可能要求调用方更新穷尽式 `match`。

## 请求目标列表中的具名排除

已注册的自定义集合支持一个正向系列目标，以及同系列的多个具名排除，例如 `SecRule FRUIT|!FRUIT:first|!FRUIT:second "@streq pear" ...`。系列名称与成员键均按 ASCII 大小写不敏感方式匹配；排除选择器是字节名称（解析保留其源拼写）。键与任一排除相等的成员都会被移除。多个排除取并集；重复排除和不存在的键均无害。无键成员（包括键为 `None`）不可能匹配排除，因此保留。空键仅匹配显式空排除（`!FRUIT:`）。提供者顺序及保留成员中的重复项均保持不变；重复候选分别求值。提供者结果为空或未知时不会匹配；提供者错误仍作为错误返回。受支持的组合刻意保持狭窄：注册系列恰有一个正向目标，所有排除都必须指向该系列且包含选择器；混合正向目标、排除其他系列、未知提供者，以及自定义排除与其他正向目标组合仍会在加载时报错。普通目标列表使用 `|`，不使用逗号。这是 Rust 扩展行为，不宣称与原生行为一致，也不意味着支持通用自定义集合目标语法。

已注册提供者系列也支持请求集合计数：使用 `&FRUIT` 计数目标和数值运算符
（例如 `@eq 2`）。编译后的规则集绑定注册的提供者；求值时使用原样选择器调用
请求感知的可失败解析器。计数是返回值的数量，而非不同键或解码后文本的数量；
空和未知选择器均计为零，提供者错误仍作为错误返回。因此会保留二进制键和值以及
重复成员。现有计数目标转换仍在计数后对十进制计数应用。未注册名称、不支持的
自定义排除形式和非数值计数运算符仍会明确报加载错误。本说明描述 Rust 提供者
合约，不宣称与原生自定义提供者行为一致。

可选的 `try_resolve_values_with_context(selector, request, context)` 钩子还会
提供当前事务只读的 `ExtensionContext`。注册变量可读取同阶段或更早阶段中先前
注册动作写入的字节值。默认实现委托给 `try_resolve_values_with_request`，因此
现有实现（包括 fallible 覆盖）保持原行为。缺失标签仍可区分（`None`）；这些值
不会持久化、跨事务共享，也不会暴露给原生变量。选择器和计数目标沿用其他注册变量
目标的同一 provider 路径。

## 保留 logdata 选择器

对于普通匹配且非链式的 `SecRule`，保留的 `logdata` 可展开注册选择器
`%{FRUIT:pear}` 或 `%{FRUIT.pear}`。注册按提供者族（`FRUIT`）绑定；提供者
收到完整的大写选择器并返回带键值，随后按不区分 ASCII 大小写的成员名选择。无匹配
展开为空字节；恰好一个成员输出其字节（包括空值）；多个匹配成员产生有类型的形状错误。
未键控 `%{FRUIT}` 保持原有至多一个未键控值约定。仅在规则匹配后惰性调用提供者；
提供者错误会中止求值并保留其类型化来源。链及其他消费者不在支持范围内。原生实现
没有对应的已注册提供者能力，因此不宣称原生兼容。证据见
`verification/gaps/REGISTERED-LOGDATA-KEYED-001.md`。

## 借用请求数据的结果

提供者可覆盖 `try_resolve_borrowed_values_with_context`，返回 `CustomVariableValueRef`，其 `Cow::Borrowed` 字节直接指向本次调用期间的请求数据。生命周期受请求借用约束；不得保留请求或返回值。默认实现沿用可失败的上下文旧钩子并适配为拥有所有权的字节，因此旧提供者及其错误行为保持兼容。普通目标和 `&NAME` 计数目标均适用；计数仍按成员数量计算，包括重复成员。
