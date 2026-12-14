# Engine configuration and custom operators

`Engine` remains stateless. `EngineConfig` is supplied per load, so configurations and compiled rulesets are isolated and can be shared safely after compilation. `Engine.load` and `Engine.load_with_operators` remain available; use `load_with_config` to combine current and future registry settings. `load_file_with_config` retains include-relative resolution and file origins in errors.

Implement `Operator` as a `Send + Sync + Debug` synchronous byte predicate, then register its SecLang name (without `@`) through `config.operators_mut()`. Registrations are resolved during compilation. Unknown names remain load errors; runtime failures remain transaction errors. The public `EngineConfig` Rustdoc example demonstrates a built-in expression and registered operator.

Transformation, variable, and action registries are not currently connected to compilation or execution by this configuration API. A registration API alone does not imply support. Their integration will extend `EngineConfig` when those execution paths are implemented.

## 引擎配置与自定义操作符

`Engine` 保持无状态。每次加载时显式传入 `EngineConfig`，因此不同配置和编译后的规则集彼此隔离，并可在编译后安全共享。原有 `Engine.load` 与 `Engine.load_with_operators` 保持可用；使用 `load_with_config` 可统一承载当前及后续注册表设置。`load_file_with_config` 保留相对于包含文件的路径解析及错误中的文件来源信息。

实现满足 `Send + Sync + Debug` 的同步字节谓词 `Operator`，再通过 `config.operators_mut()` 注册名称（不带 `@`）。编译时解析注册项；未知名称仍是加载错误，运行期失败仍是事务错误。公开 `EngineConfig` Rustdoc 示例同时演示内置表达式和注册操作符。

当前配置 API 尚未将转换、变量和动作注册表连接到编译或执行。仅有注册接口并不代表相应功能已受支持；待相关执行路径实现后再扩展 `EngineConfig`。
