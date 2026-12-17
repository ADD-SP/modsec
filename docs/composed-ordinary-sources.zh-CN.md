# 组合普通配置源单元

`Engine::load_sources_composed` 是面向带标签内存源的显式、有限范围编译入口。它通过普通引擎解析并编译所有单元，保留给定规则顺序和来源标签。在单个源单元内，受支持的 `SecDefaultAction` 可像普通加载器一样使用反斜杠物理换行续接；续接仍视为同一声明，且不会跨单元。每个单元最多声明一个默认动作；转换名称由普通编译器的加载器级内置及注册提供方解析器处理（包括重复名称），不再另设组合加载器名称清单。默认动作仅支持 `phase:1..=5,pass,log`，不支持 message/logdata/tag/severity/setvar 元数据或非默认 status；不支持项会返回带来源位置的错误，绝不静默丢弃。转换按源单元顺序分别按阶段连接，并作用于对应阶段规则。显式 `t:none` 会重置继承转换。注册的 Rust `CustomTransformation` 会编译进不可变规则集并在其中执行；这是 Rust 专属扩展，并非原生 ModSecurity 转换，且仅对所提供的 `EngineConfig` 加载器生效。`load_sources` 保持不变，仍会在一个组合流中拒绝重复默认动作。本 API 不展开 Include，也不模拟任意重复原生规则集加载。

续接回归用例将 phase-1 pass/log 默认动作拆为多行，包含 lowercase 和 trim，然后用普通 header 规则匹配 ` Apple `；它验证继承动作改变真实匹配，而不只是接受语法。缺少反斜杠的跨源单元拆分和不支持的 phase-2 续接默认动作仍被拒绝。

配置版本接受普通 `EngineConfig`，包括规则局部动作中注册的 Rust 转换；默认动作不允许调用自定义转换。空单元有效；单元内重复默认动作及不支持的默认策略会携带单元标签和物理行号报错。规则 ID、来源诊断、解析/编译错误及不支持的指令仍经普通引擎路径处理。

对无害水果标签夹具的原版 v3.0.17 重复加载测量表明，重复物理单元保留有序默认值：先大写再小写得到 `apple`，反向得到 `APPLE`，两个十六进制编码在测试输入上得到 `34313730353036633435`。较早和较晚的普通 header/TX 消费规则都观察到有效转换链；规则局部 `t:none` 可重置转换。显式后续 pass/log 不会清除先前转换；省略后续默认动作时会继承。合并配置和 Include 包装的重复默认动作均失败。原始可复现观测存于 Designer artifact `bee5d23a-21ac-4284-b4fd-9428589427ec`（36,667 字节；SHA-256 `7898dacb0db2cc6e9705a0816f4f4337a89facb89226c320a7e989ee0fe4ae15f`）；解压后运行 `bash reproduce.sh`，再运行 `python3 summarize.py`。这些是有限夹具观测，并非对原生行为的普遍等价声明。

变更前的普通多源 API 将所有单元视为一个流并拒绝重复默认动作。该行为保持不变；组合功能需显式选择。可在 `cargo test -p modsec --locked --test rule_origin` 中通过 `composed_sources::` 模块选择这些回归测试。

本次续接切片还由针对已安装、未修改 libmodsecurity v3.0.17 的源构建客户端测试：相同物理夹具分别通过独立加载调用加载，及作为连接文件加载。观测到续接声明均可接受，并对后续普通规则生效；缺少反斜杠的格式、不支持的额外声明及单元内重复默认动作控制均被拒绝。相同默认文件在两个独立调用中重复加载被接受，而精确拼接后被作为重复声明拒绝；这是测得的单元边界差异，不表示两种调用等价。夹具、运行细节和原始客户端输出保存在 `verification/gaps/T1985-native-fruit-physical-source-and-results.tar.gz` 及 Designer artifact `4173880f-98a8-40c4-bc01-41caa2768fa8`（SHA-256 `7baf6bfe86d9ed28495f26264a0de907be4f40ddcdb70f731b1bc9d28fc8c9ea`）。复现：解压后执行 `bash build.sh`、`bash run.sh`；客户端命令为 `./client successive fixtures/defaults-continued.conf fixtures/rule.conf` 和 `./client combined fixtures/defaults-continued.conf fixtures/rule.conf`。测试的续接位置有限，不代表解析器整体等价。
