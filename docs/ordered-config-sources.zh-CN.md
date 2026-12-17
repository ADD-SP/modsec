# 有序内存配置源

`Engine::load_sources` 接收带标签的 `ConfigSource`，按给定顺序将文本一次解析、编译为不可变且可复用的 `RuleSet`。标签仅用于诊断；此 API 不读取路径、不展开 `Include`，也不解析相对短语文件。文件树请使用 `Engine::load_file`。

这是一次合并解析/编译，**不等同于多次调用原生 ModSecurity `RulesSet` 加载**。设置和重复 ID 按本引擎的合并流语义处理，不应推断为原生重复加载语义。带行来源的错误保留源标签。已加载规则集不支持后续可变追加。

运行 `cargo test -p modsec --locked --test rule_origin load_sources::both_orders_compile_and_fire_rules_from_each_labeled_source -- --exact`，验证两个源的顺序反转。其余来源加载测试也可在同一二进制中通过 `load_sources::` 模块单独选择。

## v3.0.17 原生对照

离线合成对照记录为 artifact `c56b3394-4253-4f08-8aca-1c0e7a65af37`（SHA-256 `fc70b5fa5a17e1f611ad127508b315c4b00ca40a01f5bf490c1af8d1ca093f86`）。原生测试程序比较分别应用 `RulesSet` 更新与合并配置，并保留原始结果。使用归档程序及 README 中命令，对固定本地 v3.0.17 复现。局限：仅普通合成标签/配置，不访问外部目标；不宣称完整兼容或广泛语义覆盖。
