# `@noMatch` 谓词

独立的 `StringOperator::NoMatch` 操作符按字节处理，无论输入或参数为何都返回 `false`，仍供直接组件调用和 UNIT 回放使用。但它**不是** v3.0.17 的公开 SecLang 注册操作符：`@noMatch linen` 这样的操作数会按隐式正则表达式模式解析，其他未知操作符名称仍保留原有加载错误。公开规则编译器因此保留整个操作数作为模式。双语永久反例记录见 `verification/gaps/T1539-NOMATCH-PUBLIC-001.md`。

可运行以下定向检查：

```sh
cargo test -p modsec --lib operators::tests::no_match_uses_the_shared_constant_false_predicate
cargo test -p modsec-unit-replay no_match_component_dispatch_uses_shared_operator_for_fruit_bytes
```

这些合成水果标签测试不会执行原始语料，也不会准入夹具文件。测试覆盖与匹配内容无关的假结果、空字节、格式错误的输入及不支持的分派。
