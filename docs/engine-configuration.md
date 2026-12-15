# Engine configuration and custom operators

`Engine` remains stateless. `EngineConfig` is supplied per load, so configurations and compiled rulesets are isolated and can be shared safely after compilation. `Engine.load` and `Engine.load_with_operators` remain available; use `load_with_config` to combine current and future registry settings. `load_file_with_config` retains include-relative resolution and file origins in errors.

Implement `Operator` as a `Send + Sync + Debug` synchronous byte predicate, then register its SecLang name (without `@`) through `config.operators_mut()`. Implement `Action` as a synchronous `Send + Sync + Debug` action and register it through `config.actions_mut()`. Both registries are resolved during compilation and may be used together for `SecRule` processing from memory or `load_file_with_config`. Unknown names remain load errors; runtime failures remain transaction errors. The public `EngineConfig` Rustdoc example demonstrates a built-in expression and registered operator; see [custom actions](custom-actions.md) for an action example.

Registrations reject names already dispatched unconditionally as built-ins, with typed `Builtin` registration errors. Operator built-in aliases and case-insensitive spelling follow operator dispatch; action built-ins are protected case-insensitively. Names outside the current built-in vocabulary remain available for custom implementations. Invalid syntax and duplicate names have separate registration errors.

Registrations reject names already dispatched unconditionally as built-ins, with typed `Builtin` registration errors. Operator built-in aliases and case-insensitive spelling follow operator dispatch; action built-ins are protected case-insensitively. Names outside the current built-in vocabulary remain available for custom implementations. Invalid syntax and duplicate names have separate registration errors.

`EngineConfig` can also hold a `TransformationRegistry` through `transformations_mut()` or `with_transformations()`. This is a composable configuration slot only: the current loader does not resolve or execute custom transformation syntax. Do not infer transformation support from successful registration. Variable registry integration is not part of this configuration API yet.

## 引擎配置与自定义操作符

`Engine` 保持无状态。每次加载时显式传入 `EngineConfig`，因此不同配置和编译后的规则集彼此隔离，并可在编译后安全共享。原有 `Engine.load` 与 `Engine.load_with_operators` 保持可用；使用 `load_with_config` 可统一承载当前及后续注册表设置。`load_file_with_config` 保留相对于包含文件的路径解析及错误中的文件来源信息。

实现满足 `Send + Sync + Debug` 的同步字节谓词 `Operator`，再通过 `config.operators_mut()` 注册名称（不带 `@`）。实现同步的 `Action` 并通过 `config.actions_mut()` 注册。两类注册表均在编译时解析，可共同用于内存规则或 `load_file_with_config` 加载的 `SecRule`。未知名称仍是加载错误，运行期失败仍是事务错误。公开 `EngineConfig` Rustdoc 示例演示内置表达式和注册操作符；动作示例见[自定义动作](custom-actions.zh-CN.md)。

`EngineConfig` 也可通过 `transformations_mut()` 或 `with_transformations()` 保存 `TransformationRegistry`。这只是可组合的配置槽位：当前加载器不会解析或执行自定义转换语法。注册成功不代表已支持转换功能。变量注册表集成目前尚未加入此配置 API。
