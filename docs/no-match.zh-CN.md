# `@noMatch` 谓词

公开的 `StringOperator::NoMatch` 操作符按字节处理，无论输入或参数为何都返回 `false`。规则求值器中的常量假 `MethodOperator::NoMatch` 分支也调用同一个内部谓词。UNIT 回放适配器将 `noMatch` 组件操作分派给公开操作符；格式错误的十六进制数据和未知操作名称仍作为适配器错误处理。

可运行以下定向检查：

```sh
cargo test -p modsec --lib operators::tests::no_match_uses_the_shared_constant_false_predicate
cargo test -p modsec-unit-replay no_match_component_dispatch_uses_shared_operator_for_fruit_bytes
```

这些合成水果标签测试不会执行原始语料，也不会准入夹具文件。测试覆盖与匹配内容无关的假结果、空字节、格式错误的输入及不支持的分派。
