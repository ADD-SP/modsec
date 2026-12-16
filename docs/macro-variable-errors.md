# Macro variable resolution errors

Ordinary textual macro expansion preserves a typed `VariableResolutionError` instead of flattening it into an `InvalidMacro` diagnostic. `StateError::VariableResolution` carries the macro reference and resolver source; a public `TransactionError::State` exposes that source through the standard error chain. Callers can downcast without parsing display text. Other malformed macro syntax continues to use `InvalidMacro`.

This change does not alter assignment or chain semantics, nor does it make clock failures reproducible through environment manipulation. The deterministic component regression constructs the typed boundary error directly and verifies context, display, and source downcasting. Existing regressions cover successful live time values, absent variables, illegal selectors, and transaction-local state. No native differential replay was performed: there is no deterministic ordinary input that induces the platform clock failure. This is a scoped error-contract replay record, not a claim of native compatibility for failures.

Affected §6.4 project-authored unsafe objects: none; no unsafe code or dependency changed.

# 宏变量解析错误

普通文本宏展开会保留类型化的 `VariableResolutionError`，而不会将其压平成 `InvalidMacro` 诊断文本。`StateError::VariableResolution` 包含宏引用和解析器错误源；公开的 `TransactionError::State` 通过标准错误链暴露该错误源。调用方可直接向下转型，无需解析显示文本。其他格式错误仍使用 `InvalidMacro`。

此变更不改变赋值或规则链语义，也不会通过环境操纵制造时钟故障。确定性组件回归直接构造类型化边界错误，并验证上下文、显示文本和错误源向下转型。现有回归覆盖成功的实时时间值、缺失变量、非法选择器和事务隔离。未执行原生差异回放：不存在可确定性触发平台时钟故障的普通输入。这是限定范围的错误契约回放记录，不代表已验证原生错误兼容性。

§6.4 受影响的项目自有 unsafe 对象：无；未修改 unsafe 代码或依赖。
