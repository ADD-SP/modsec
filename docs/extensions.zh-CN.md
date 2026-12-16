# Rust 扩展

Rust 扩展 API 通过 `EngineConfig` 配置，采用同步调用。已注册的标量 `Variable` 可在直接规则保留的普通 `msg` 和 `logdata` 中以 `%{NAME}` 引用，即使它不是规则目标。编译后的规则保留注册 Provider 绑定；每个匹配事务都使用该事务的请求和公开 `ExtensionContext` 解析。Provider 错误以强类型事务错误返回，并保留其来源。缺失值展开为空文本；存在但为空的标量也贡献空文本。

本增量在保留消息文本中支持裸注册标量名称，且最多一个无键值。多个值和带键值会明确报错，不会静默投影。链式规则以及响应/赋值消费者不属于此路径；不得假定这些不支持的消费者会自动获得注册变量。现有原生宏、针对目标的注册变量消费及 `MATCHED_VAR` 保持原有解析行为。请通过现有变量注册表注册名称；不要将此能力当作引擎事务状态的替代品。

完整的本地示例和回归测试见 `examples/registered_variable_logdata.rs` 与 `tests/registered_variable_logdata.rs`。不提供对应的原生扩展 API。
