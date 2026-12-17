# 有界的方法规则单元组合

`Engine::load_method_sources` 同步编译按调用方顺序排列的 N 个、分别标注来源的配置单元；原有 `Engine::load_method_units` 双单元接口仍作为兼容封装保留。此有限子集允许普通 `REQUEST_METHOD` 规则，以及任意单元中的可选 `SecRuleEngine On|Off|DetectionOnly` 设置。第一个显式模式优先；若缺省，则采用后续第一个显式模式或通常的 DetectionOnly 默认值。规则按顺序经一次普通编译流程编译，诊断保留各自来源标签（包括重复标签）。其他指令、其他规则目标以及链式/拆分语法均返回强类型 `SourceError`，不会静默丢弃内容。此 API 不合并 `RuleSet` 存储。现有 `load_sources` 仍保留单一组合流语义。

公开回归 `method_units` 检查三单元顺序、中间不匹配、重排、重复标签、重复 ID、单元间 continuation 边界、已有事务存续时无效候选的原子失败及不支持的组合；并测量了这一差异：第一单元 On、第二单元 Off 时，`load_method_units` 中的水果方法拒绝规则会产生干预；拼接后调用 `load_sources` 则采用后者 Off 设置并继续处理。参与设计者的 ModSecurity v3.0.17 原生调查证据归档于 artifact `992bb4b3-7bca-47b1-9822-491824626697`；它仅是设计依据。`verification/method-units/README.md` 记录使用水果方法标签和独立顺序原生加载的有限证据及局限；不代表一般重复原生加载或语法兼容性结论。

运行 `cargo test -p modsec --locked --test arguments method_units::`。原生比较使用本地隔离环境，不发送网络流量。参与设计者的复现包 artifact `2026c2b3-8518-4c98-b9f2-060ac4906dbb` 与双语报告 artifact `00b7ddb4-5f84-4a3d-9514-7dc386c9b0a0` 记录了 9 种情形、36 个事务：三单元 APPLE 命中顺序 712401、712403，中间 PEAR 不匹配；并覆盖逆序、各标签匹配、重复来源标签、重复 ID 和 continuation 控制。原生后续加载失败后，先前成功前缀仍有效：原生重复加载并非原子操作，加载时也没有存活事务。因此原生结果不能证明 Rust 发布原子性（由 Rust 回归测试覆盖），也不代表任意多文件语义或一般语法兼容性。
