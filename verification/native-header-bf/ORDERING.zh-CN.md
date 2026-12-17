# Native 审计 B/F 重复请求头顺序对照

## 范围与结果

这是在记录所示 Linux/GCC 14/libstdc++ 环境下，对普通合成水果标签请求头和响应头与未经修改的 ModSecurity v3.0.17 进行的有限第一阶段对照。不保证其他平台、任意请求头名称或数量、环境、审计部分或格式具有相同的 `unordered_multimap` 顺序，也不宣称全面兼容。未使用真实策略、敏感值、流量、干预或安全测试。Native 仅写入受控临时目录中的本地 Serial 文件。

ModSecurity PR #1054 评论 7797773785 的公开反例及 7797961356 的补充均保留于 `public_minimal` 夹具。B 输入为 `X-Quince: golden`、`X-Lime: green`、`X-Quince: ripe`；F 也以 Plum、Fig 重复头和 Date 构造交错输入。在实测 Native 环境中，同名头会聚合，同时保持原始值关联和大小写拼写。不同名称的哈希冲突和 rehash 也影响顺序，因此这不是一般的首次出现名称排序。源代码解释和控制用例见 `BEFORE.md`；完整原始有序观测、双方共用的物理 `.conf`/`.tsv` 夹具、源码客户端、筛选后的环境/版本信息及复现步骤均存于 `paired-before-source-raw.tgz`。

Rust 改动在本次有限初始 reserve 和一次 rehash 的实测范围内，模拟小写 ASCII 字节和、忽略大小写的键等价、GCC 14/libstdc++ 桶插入及 rehash 顺序，以及反向解析行为。请求和响应部分共用该顺序函数；序列化分帧、部分顺序、缺失事实的强类型错误及借用头部的生命周期保持不变。这只是特定环境的模型，不表示其他标准库具有相同顺序。

## 来源与验证边界

参与设计者 BEFORE：证据包 `8f3bff70-645d-4943-bb07-7eaf28955630`，SHA-256 `5e74f4aba6603c871d00a6b160e5a8109c909c20425d14977b2ab232db470162`，源码端点 `a683a0b49b3d601966665d8231bdf4dd13059903`。包含 48 组固定对照（12 个输入 × ABZ/AFZ/ABFZ/AZ）：整条 Serial 字节相同 23 组、顺序不同 23 组、缺少 F 事实的强类型限制 2 组（不计为匹配）。在这 48 组中，Native 内存输出与本地物理 Serial 输出相同。精确用例矩阵和规范化边界见源码报告。该 BEFORE 属于作者侧证据，不是独立审查结论。

已请求配对设计者针对确切实现检查点执行 AFTER。该证据入库前，本报告不宣称已经完成配对 AFTER 确认。`crates/modsec/src/lib.rs` 的永久测试覆盖实测的重复、大小写变化、无重复哈希冲突及十二个名称 rehash 顺序。现有 `audit_text` 测试继续覆盖 B/F 两种序列化器及缺失事实错误。

未新增或修改 unsafe/FFI 代码；无 §6.4 受影响对象。未修改 query/evaluator/readback、审计通道、规则行为或外部 sink。
