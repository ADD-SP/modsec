# 操作符扩展名称

`OperatorRegistry` 是 Rust 引擎的扩展 API；这不表示 libmodsecurity 提供操作符注册接口。注册自定义名称时不带 `@`。注册、重复项检测、查找和规则编译均采用 ASCII 不区分大小写的名称。解析为内置操作符的名称会以类型化错误 `OperatorRegistrationError::Builtin` 拒绝；`streq`、`containsWord` 和 `strmatch` 的任意大小写形式均属保留名称。近似但不同的名称（例如 `fruitLabel`）仍可注册，并可通过 `@FRUITLABEL` 调用。

回归测试 `operator_name_contract` 检查名称保留、普通内置操作符（`@streq`、`@containsWord` 及混合大小写 `@StRmAtCh`）、多次匹配和不匹配事务中的已注册 provider 调用，以及不区分大小写的重复项和查找。
