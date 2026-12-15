# 引擎配置与自定义操作符

`Engine` 保持无状态。每次加载时显式传入 `EngineConfig`，不同配置及编译后的规则集彼此隔离，并可在编译后安全共享。原有 `Engine.load` 与 `Engine.load_with_operators` 保持可用；使用 `load_with_config` 可组合注册表设置。`load_file_with_config` 保留相对于包含文件的路径解析及错误中的文件来源信息。

实现满足 `Send + Sync + Debug` 的同步字节谓词 `Operator`，通过 `config.operators_mut()` 注册 SecLang 名称（不带 `@`）。实现同步 `Action` 并通过 `config.actions_mut()` 注册。两类注册表均在编译时解析，可共同用于内存规则或 `load_file_with_config` 加载的 `SecRule`。未知名称仍是加载错误，运行期失败仍是事务错误。公开 `EngineConfig` Rustdoc 示例演示内置表达式和注册操作符；动作示例见[自定义动作](custom-actions.zh-CN.md)。

注册名称若会被内置分派无条件识别，则以带类型的 `Builtin` 注册错误拒绝。操作符内置别名及大小写行为遵循实际分派（不区分大小写）；动作内置名称按不区分大小写方式保护。当前内置词汇之外的名称仍可注册自定义实现。无效语法和重复名称分别返回独立注册错误。

`EngineConfig` 也可通过 `transformations_mut()` 或 `with_transformations()` 保存 `TransformationRegistry`。当前加载器不会解析或执行自定义转换语法；注册成功不代表支持转换功能。变量注册表集成目前也不属于此配置 API。
