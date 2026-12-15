# 有界的方法规则单元组合

`Engine::load_method_units` 编译一对范围受限、分别解析的配置单元：第一个单元可为空或仅含 `SecRuleEngine On|Off|DetectionOnly`；第二个单元可含可选引擎模式及普通 `REQUEST_METHOD` 规则。第一个显式模式优先；若缺省，则采用第二个显式模式或通常的 DetectionOnly 默认值。规则仅从第二单元编译一次，诊断保留其来源标签。其他指令、其他规则目标以及链式/拆分语法均返回强类型 `SourceError`，不会静默丢弃内容。此 API 不合并 `RuleSet` 存储。现有 `load_sources` 仍保留单一组合流语义。

公开回归 `method_units` 测量了这一差异：第一单元 On、第二单元 Off 时，`load_method_units` 中的水果方法拒绝规则会产生干预；拼接后调用 `load_sources` 则采用后者 Off 设置并继续处理。参与设计的 ModSecurity v3.0.17 原生调查证据归档于 artifact `992bb4b3-7bca-47b1-9822-491824626697`；其使用合成方法测得拆分 On→Off 会阻断、组合 On→Off 不阻断。该证据属于设计依据，并非对 Rust API 的独立验证。

运行 `cargo test -p modsec --locked --test method_units`。
