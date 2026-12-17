# 普通组合标签的宿主日志交付

## 范围与设计

T-2534 根据公开 PR #1215 评论 #7818917775 修复。只测离线合成
`REQUEST_METHOD` 等值匹配、引擎 On、审计引擎 Off、普通非链式 `pass`
规则及阶段 1/2。不使用审计接收端、渲染、实际策略、干预、官方测试输入、
插桩或外部流量。

基线 `0f389ba454d4e71585332ee991936ebd42269c55` 中，公开反例
`pass,nolog,auditlog` 在 Rust 的原生兼容记录流中保留一条记录，但不交付
Observer 回调。未经修改的原版 3.0.17 同时交付默认文本及结构化回调并保留
一条记录。无消息字段、字面 msg/logdata、阶段 2 和连续两个独立 OPTIONS
事务均可复现；GET 对照为空。修复前永久回归因回调预期 1、实际 0 失败，
非法标签参数回归通过。

根因：旧式 `log` 标志为 false 时求值器跳过所有回调，虽然最终有序交付开关
已恢复记录保留。修复在跳过之前，依据已有开关交付已保留的普通记录。
保持旧式 `messages()`/`on_message` 语义、已有 log 交付、链、审计状态和干预
路径不变，不再把旧式视图作为原生兼容交付的前提。新增交付的 occurrence
索引 `retained_messages()`；已有回调仍使用原来的旧式索引。Rustdoc 明确
说明此区别。原始元数据字节及普通匹配原因沿用现有投影。

没有依赖、FFI、unsafe 块/函数/实现或受 unsafe 依赖的不变量的直接或间接
变更。新增分支仅以事务内借用数据调用已有安全 Observer API，并保持 panic
隔离；检测器和头部桥接的输入、生命周期及契约不变。这是作者影响清单，
不是独立 Safety 结论。

## 复现与证据

```sh
bash verification/ordinary-label-delivery/run.sh /tmp/ordinary-label-delivery
cargo test -p modsec --locked --test message_logging
```

脚本编译两端公开客户端。原版使用已发布安装版 3.0.17 的 `ModSecurity`、
`RulesSet`、`Transaction`、默认文本和结构化服务器日志回调及公开保留向量。
Rust 使用 `Engine::load`、事务阶段接口、`Observer`、`messages()` 和
`retained_messages()`。24 份配置均运行 GET/OPTIONS/OPTIONS/GET，每种模式
96 个事务、192 个阶段快照。标签为 `nolog,auditlog`、`auditlog,nolog`、
`nolog`、`log`、`log,noauditlog`、`noauditlog,log`，各含阶段 1/2 与无字段或
字面消息/数据变体；后两组保护 #1212 的有序抑制/恢复及旧式保留行为。

`compare.py` 断言加载成功、阶段结果、结构化回调和保留字段顺序、原版文本
回调数量和字面字段、事务隔离及 Rust 旧式视图数量不变。仅对这些固定无字段
输入把原版空串和 Rust 缺省字段归一化为空，不证明一般缺省/空串等价。
不比较时间戳和宿主格式，原始文本仍保存。

开发证据归档 `0bd645a9-054d-4ba6-8cfe-d7f609282cbf`，SHA256
`211eeec6ee894fcd5b844ee488e9b4206660db1347529cd62e5f423769473a62`，保存基线与
修复后的全部原始输出、修复前失败回归、213 项消息测试成功记录、命令及版本
凭据。基线如上，开发修复版本为 `48aafb5028b4fe02923d979dfc672a3ca9d2146f`。
修复后 24 组均一致。最终精确干净 head 的构建、测试、Clippy 和格式证据在 PR
另行报告，不把开发结果重标为最终结果。

环境：Linux x86_64、rustc 1.100.1、Cargo 1.100.1、nightly rustfmt 1.12.0
(cb1dc3302d)，继承 Cargo 标志和目标目录不变。`pkg-config` 和原版运行时均
报告 3.0.17，发布包 SHA256 为
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。

## 局限

有限普通兼容证据，不是完整兼容性、unsafe 证明、官方测试、随机验收或审计
等价性。未宣称覆盖链、干预规则、其他引擎模式、启用审计的接收端、阶段 3–5、
通用文本渲染、转义/二进制字段或无关匹配行为。Gap 保持等待独立集成复验。
