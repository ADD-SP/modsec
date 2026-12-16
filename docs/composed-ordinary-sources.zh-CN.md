# 组合普通配置源单元

`Engine::load_sources_composed` 是面向带标签内存源的显式、有限范围编译入口。它通过普通引擎解析并编译所有单元，保留给定规则顺序和来源标签。每个单元最多声明一个 `SecDefaultAction`；当前仅支持 `phase:1,pass,log` 及按序重复的 `t:lowercase`、`t:uppercase`、`t:trim`、`t:hexEncode`。这些转换列表按源单元顺序连接，并作用于普通 phase-1 规则，包括 `REQUEST_HEADERS` 和 `TX` 使用方。带有 message/logdata/tag/severity/setvar 元数据或非默认 status 的默认动作会返回带来源位置的“不支持”错误；组合入口不会静默丢弃这些元数据。规则级显式 `t:none` 会重置继承转换。`load_sources` 保持不变，仍会在一个组合流中拒绝重复默认动作。本 API 不展开 Include，也不模拟任意重复原生规则集加载。

配置版本接受普通 `EngineConfig`，包括规则局部动作中注册的 Rust 转换；默认动作不允许调用自定义转换。空单元有效；单元内重复默认动作及不支持的默认策略会携带单元标签和物理行号报错。规则 ID、来源诊断、解析/编译错误及不支持的指令仍经普通引擎路径处理。

对无害水果标签夹具的原版 v3.0.17 重复加载测量表明，重复物理单元保留有序默认值：先大写再小写得到 `apple`，反向得到 `APPLE`，两个十六进制编码在测试输入上得到 `34313730353036633435`。较早和较晚的普通 header/TX 消费规则都观察到有效转换链；规则局部 `t:none` 可重置转换。显式后续 pass/log 不会清除先前转换；省略后续默认动作时会继承。合并配置和 Include 包装的重复默认动作均失败。原始可复现观测存于 Designer artifact `bee5d23a-21ac-4284-b4fd-9428589427ec`（36,667 字节；SHA-256 `7898dacb0db2cc6e9705a0816f4f4337a89facb89226c320a7e989ee0fe4ae15f`）；解压后运行 `bash reproduce.sh`，再运行 `python3 summarize.py`。这些是有限夹具观测，并非对原生行为的普遍等价声明。

变更前的普通多源 API 将所有单元视为一个流并拒绝重复默认动作。该行为保持不变；组合功能需显式选择。回归测试：`cargo test -p modsec --locked --test composed_sources`。
