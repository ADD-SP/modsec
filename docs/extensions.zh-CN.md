# Rust 扩展

Rust 扩展 API 通过 `EngineConfig` 配置，采用同步调用。已注册的标量 `Variable` 可在直接规则保留的普通 `msg` 和 `logdata` 中以 `%{NAME}` 引用，即使它不是规则目标。编译后的规则保留注册 Provider 绑定；每个匹配事务都使用该事务的请求和公开 `ExtensionContext` 解析。Provider 错误以强类型事务错误返回，并保留其来源。缺失值展开为空文本；存在但为空的标量也贡献空文本。

注册变量插值取决于具体消费者；不得推断所有宏、规则及链式位置均支持。现有原生宏、针对目标的注册变量消费及 `MATCHED_VAR` 保持原有解析行为。请通过现有变量注册表注册名称；不要将此能力当作引擎事务状态的替代品。

完整的本地示例和回归测试见 `examples/registered_variable_logdata.rs` 与 `tests/grouped_sources/registered_variable_logdata.rs`。不提供对应的原生扩展 API。

### 普通消息中的已注册标量（有限增量）

匹配成功的非链式规则可在普通 `msg` 模板中展开 `FRUIT` 等已注册裸标量；仅在规则匹配后才调用 provider。provider 必须返回零个或一个无键值。缺失值展开为空文本；显式空值仍是成功的空值；多个值或带键值会产生带类型的事务错误。Provider 错误保留其类型。使用字节元数据的消息回调观察到的字节与保存的消息一致，不会规范化无效 UTF-8。更新后的消息模板遵循同样规则。此保留消息路径仅适用于非链规则，不支持链消息消费者中的注册 provider 展开。原生内建宏仍独立支持；Rust provider 不代表原生扩展能力。

### TX 赋值中的注册变量

普通非链规则或 `SecAction` 可将注册值用作静态目标 TX 赋值的完整右侧，例如 `setvar:tx.fruit=%{FRUIT}`。静态带键选择器 `%{FRUIT:pear}` 或 `%{FRUIT.pear}` 按键（ASCII 大小写不敏感）选择；无匹配成员会成为空字节。裸选择器接受零个值（空字节）或恰好一个无键值。多个值、裸标量返回带键值或多个键匹配会产生类型化事务错误；此类错误不会部分覆盖目标。Provider 故障仍作为错误返回。请求/上下文感知的借用 provider 在赋值点同步解析，因此可读取同一事务中较早写入的扩展上下文。赋入字节成为普通 TX 状态，后续规则或宿主 API 可读取。

不支持前缀/算术插值、目标宏，也不支持链规则中的注册变量赋值（加载时拒绝）。这是 Rust provider 语义，不表示原生扩展兼容。测试位于 `tests/grouped_sources/registered_variable_logdata.rs`，执行 `cargo test --locked -p modsec --test extension_regressions registered_variable_logdata::`。

扩展与类型化失败回归共享 `cargo test --locked -p modsec --test extension_regressions`；`custom_extensions::`、`fallible_variable::`、`file_loader_configured_registration::`、`name_resolution::`、`registered_variable_logdata::` 与 `typed_failures::` 模块仍支持单项测试过滤。例如：`cargo test --locked -p modsec --test extension_regressions registered_variable_logdata::`。

## 变量目标失败观察

`Observer::on_extension_failure` 在已注册变量目标或计数目标的实际调用失败时，
提供事务标识、阶段、实际规则或链成员 ID、选择器、类别及借用的原始
`TransactionError`。在同步回调期间检查强类型错误来源；若需后续使用，
仅复制宿主需要的元数据。现有错误和观察回调不变，不重新调用提供者。
成功、未知或空结果不会产生失败事件。回调 panic 会被捕获，事务输入无需
具有静态生命周期。本有限增量路径不覆盖赋值或日志数据宏展开、操作符
及转换；这些路径没有事件不代表成功。
