# 同步扩展组合

`EngineConfig` 可在一次编译中组合自定义字节变量集合、`CustomTransformation`、`Operator` 和 `Action`。将 `Observer` 附加到生成的不可变 `RuleSet`，即可跨线程克隆/共享规则集。事务在其生命周期内借用请求字节，因此 scoped thread 可处理栈上输入，无需复制为 `'static`。完整组合测试涵盖动作标签顺序、匹配/未匹配事件、事务隔离、规则集替换及未配置 loader 的拒绝行为，可运行 `cargo test -p modsec --test extension_composition`。

测试夹具按字节工作：集合返回 `pear` 和 `plum`，转换为候选值添加 `fruit:` 前缀，操作符比较字节。匹配规则按声明顺序执行两个动作。注册表是编译输入；后续未配置注册表的加载会拒绝自定义名称，而不会静默忽略。宿主选择新规则集时，既有事务仍保留原规则集。
