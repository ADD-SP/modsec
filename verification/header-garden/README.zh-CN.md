# 普通请求/响应头投影与捕获修复（T-2564）

本次仅用新编写的 C++/安全 Rust 公共 API 客户端和本地内存合成花园标签。
无网络流量、官方语料、历史捕获、插桩、chain 或 multiMatch 工作。
唯一基准为未经修改的 ModSecurity 3.0.17。发布包 SHA-256：
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。
pkg-config 为 3.0.17；运行时版本另记。GNU C++ 14.2.0-19；
Rust/Cargo 1.100.1；nightly rustfmt 1.12.0 (cb1dc3302d)。
沿用 Cargo 设置，未修改依赖、feature 或工具链。

生产修复前为集成主线 `edc150fff08b023144f65b0ad53e58c794a5eb8b`；
仅客户端/证据提交 `e4a068e544128d27087a0b21dc4e7987bdeabd70`
生产代码相同。修复后为 `2aa48cbe6ad04f56cee5022174ce161a39097575`。
本结果是参与实现者的有限自测，不是独立 §5.1 结论或 Gap 关闭。

## 复现与实际结果

`sh verification/header-garden/reproduce.sh /tmp/header-garden`。
两端读取同一物理规则和 TSV 输入，每配置加载一次，依次创建九个独立事务。
相同头按相同顺序提供给请求和响应；依次处理请求头/体、响应头/体及日志。
原版要求所有阶段返回 1；Rust 要求公共阶段调用成功，不比较两端返回值数值。
D 为结构化投递，R 为保留消息，T 分隔事务；仅记录消息和 logdata，
不记录或规范化随机 ID、时间等字段，不输出精确阶段返回值。

12 配置覆盖请求/响应值和 NAMES 的裸、字面量、模式选择，共 108 对事务，
每轮每端 540 次阶段调用。覆盖 X-Herb/X-Leaf 大小写、交错重复、调换顺序、
空值、不匹配、缺失、空事务及 Orchard/Basket。`before/` 保留真实差异，
`after/` 的 12 组完整输出全部逐字节一致。
不宣称其他日志字段、审计/干预、任意动作、操作符调用顺序副作用、
完整 TX 枚举或普遍兼容。

修复前 Rust 客户端临时放在共享 request_fields 测试内；相同功能代码现为
`crates/modsec/examples/header_garden.rs`。仅按 LOAD/T/D/R 前缀去掉构建/
测试框架输出；独立示例直接输出这些记录。原版代码为 native.cpp。
保留结果对应构建和执行均成功。初稿额外 '=' 路径分隔符被原版拒绝，已在
收集前同步修正；测试相对路径错误也改为绝对路径。这些准备失败不计通过。

## 分开的根因与永久回归

1. #1154 评论 7820706153 的字面量 NAMES 后续拼写差异来自重复项动作重放顺序，
   并非大小写字节被折叠。即时日志相同；原版先 x-herb 后 X-Herb，旧 Rust 相反。
   修复反转完整名称/值上下文，保留物理名称关联。
2. 模式值/NAMES：旧请求和响应 NAMES 效果使用物理输入顺序，原版使用字典投影。
   修复复用安全集合策略确定标量及动作顺序，不改调用方数据。
3. #1096 评论 7820786491 的 SELECTOR-A2-HEADER-CAPTURE-001：
   元数据前进但只保留首次正则捕获。修复保留裸/模式头的成功捕获，
   模式按同一投影索引选择最终捕获，区间与变换后主体始终成对。
   字面量值捕获及原有响应值投影保持不变。

以上相邻但不混为单一根因。没有全局大小写修复、全局捕获反转或混合选择器修改。
新行为仅适用于普通正向单头选择器，排除 chain、multiMatch、目标更新、
负向正则和混合族。`minimized/capture.conf` 完全移除混合重放，
保留 Orchard/Basket 问题；用 native 客户端和同目录 inputs.tsv 可重跑，
原版输出保存在 capture.native。

永久生效的共享 `request_fields::header_garden` 模块断言固定原版
保留/投递输出、公共 TX 状态、后续回读、响应阶段可见性、事务隔离、
最小 Basket 捕获及非法正则加载错误；不从当前 Rust 生成期望。
命令：`cargo test -p modsec --test request_fields --locked header_garden`。
#1096 原有忽略回归不在本次主线基线中，已具体请求其作者 agent-5897
在本修复集成后保留并启用。自己的生效保护不依赖该步骤，原始记录不被替换。

## §6.4 与未决范围

生产仅改 evaluate.rs，无依赖、公共契约、FFI、unsafe 对象或所有权/生命周期
表示变化。涉及安全分类器、候选捕获/标量选择、两个普通 TX 赋值调度路径、
native_order_indices、variables::collection_indices、collection_order::indices、
TX 写入/宏展开及保留/投递消息，均为安全 Rust。旧 CXX 头桥接已不存在。
正则仍经安全 pcre2 接口；不增加调用、不改输入主体或 FFI 所有权契约。
未识别新增/修改/间接受影响的项目自写 unsafe 对象；不对其他检测器/XML/时钟
包装作验证结论。须由第二位独立审查者复核清单；功能测试不能替代 Safety。

Gap 在独立当前提交及集成验证完成前保持开放。#1154 其他残留
（参数名模式、TX 大小写标签）、广泛头联合/排除/计数、自定义操作符顺序、
rehash/碰撞普遍性及 chain/multiMatch 均不在修复结论内。
对照不能代替干净构建、workspace、Clippy、fmt；各项须单独记录命令和版本。
