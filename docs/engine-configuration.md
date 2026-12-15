# Engine configuration and custom operators

`Engine` remains stateless. `EngineConfig` is supplied per load, so configurations and compiled rulesets are isolated and can be shared safely after compilation. `Engine.load` and `Engine.load_with_operators` remain available; use `load_with_config` to combine current and future registry settings. `load_file_with_config` retains include-relative resolution and file origins in errors.

Implement `Operator` as a `Send + Sync + Debug` synchronous byte predicate, then register its SecLang name (without `@`) through `config.operators_mut()`. Implement `Action` as a synchronous `Send + Sync + Debug` action and register it through `config.actions_mut()`. Both registries are resolved during compilation and may be used together for `SecRule` processing from memory or `load_file_with_config`. Unknown names remain load errors; runtime failures remain transaction errors. The public `EngineConfig` Rustdoc example demonstrates a built-in expression and registered operator; see [custom actions](custom-actions.md) for an action example.

Registrations reject names already dispatched unconditionally as built-ins, with typed `Builtin` registration errors. Operator built-in aliases and case-insensitive spelling follow operator dispatch; action built-ins are protected case-insensitively. Names outside the current built-in vocabulary remain available for custom implementations. Invalid syntax and duplicate names have separate registration errors.

`EngineConfig` also accepts custom transformations and variables through `transformations_mut()` and `variables_mut()` (or the corresponding builder methods). `load_with_config` resolves these registrations while compiling a ruleset: registered transformations run in rule transformation sequences, and registered variables resolve as rule targets. Unknown names remain load errors; runtime provider failures remain transaction errors. For the deliberately bounded transformation behavior, see [custom transformations](custom-transformations.md); for variable selectors, request-aware resolution, and supported target forms, see [custom variables](custom-variables.md). These extensions do not imply complete native syntax parity.

## 引擎配置与自定义操作符

`Engine` 保持无状态。每次加载时显式传入 `EngineConfig`，因此不同配置和编译后的规则集彼此隔离，并可在编译后安全共享。原有 `Engine.load` 与 `Engine.load_with_operators` 保持可用；使用 `load_with_config` 可统一承载当前及后续注册表设置。`load_file_with_config` 保留相对于包含文件的路径解析及错误中的文件来源信息。

实现满足 `Send + Sync + Debug` 的同步字节谓词 `Operator`，再通过 `config.operators_mut()` 注册名称（不带 `@`）。实现同步的 `Action` 并通过 `config.actions_mut()` 注册。两类注册表均在编译时解析，可共同用于内存规则或 `load_file_with_config` 加载的 `SecRule`。未知名称仍是加载错误，运行期失败仍是事务错误。公开 `EngineConfig` Rustdoc 示例演示内置表达式和注册操作符；动作示例见[自定义动作](custom-actions.zh-CN.md)。

`EngineConfig` 也可通过 `transformations_mut()` 和 `variables_mut()`（或对应构建方法）配置自定义转换和变量。`load_with_config` 会在编译规则集时解析这些注册项：已注册转换会在规则转换序列中运行，已注册变量可作为规则目标解析。未知名称仍是加载错误；提供者运行期错误仍是事务错误。受限的转换行为见[自定义转换](custom-transformations.md)；变量选择器、请求感知解析及支持的目标形式见[自定义变量](custom-variables.zh-CN.md)。这些扩展不代表完整的原生语法兼容性。
