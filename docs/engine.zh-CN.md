# 引擎使用指南

本文介绍当前同步 Rust API；不宣称已完全兼容 ModSecurity。

## 编译与处理阶段

`Engine::compile_source(source_id, bytes)` 解析并编译内存中的 SecLang。可使用 `Engine::compile_file(path)` 加载文件及其本地 include，或显式解析后调用 `Engine::compile_with(&ast, registry)`。这些方法均返回 `Result<Engine, EngineError>`。编译后的引擎和注册表快照不可变，可共享使用。

引擎事务在其生命周期内借用输入。可用借用字节切片或自有 `Cow` 数据构造 `TransactionInput`，调用 `engine.transaction(&input)`，再同步调用 `process_phase(Phase::...)`。阶段包括 Connection、Uri、RequestHeaders、RequestBody、ResponseHeaders、ResponseBody 和 Logging；宿主应按自身生命周期处理适用阶段。处理后检查 `state()` 和 `intervention()`。错误通过返回值传递，不会打印。

## 规则热加载与并发

在请求处理路径之外构造替换 Engine，再用宿主选择的同步机制发布（例如将其置于 `RwLock` 保护的 `Arc` 中）。事务借用原引擎，因此已有事务继续使用旧规则完成处理，新事务可使用替换后的引擎。Engine 不可变；事务状态彼此独立。`borrowed.rs` 演示如何在线程作用域中将持有借用请求字节的事务移交给工作线程，而不延长输入生命周期。

## 扩展

`RegistryBuilder` 可注册 `OperatorFactory`、`TransformationFactory`、`ActionFactory`、`VariableFactory` 和 `Observer`。实现均为同步调用。工厂编译载荷；运行时回调接收作用域受限的能力上下文和字节切片。规则可按名称引用操作符和转换，动作及变量也按名称引用。注册 Observer 后，每个事务会创建对应 observer，以接收引擎发出的执行事件。`examples/extension.rs` 展示全部五类契约。可以注册扩展不表示所有 SecLang 结构或引擎功能都已实现。

## 当前范围与限制

API 和实现仍在演进。支持的指令、操作符、转换、动作、变量、集合、配置及事务行为，仅限当前实现实际具备的范围。依赖某项功能前请查阅 crate 文档与测试。本文不宣称完全兼容 v3.0.17 或 CRS。插件通过 Rust 值静态注册；不支持动态加载或异步回调。

## 构建示例

在工作区根目录运行：`cargo run -p modsec --example borrowed` 和 `cargo run -p modsec --example extension`。
