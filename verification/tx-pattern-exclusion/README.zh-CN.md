# TX 名称模式与字面排除项（T-2536）

仅通过公开客户端进行离线普通合成 pass/log 功能兼容性检查。基线为
`0f389ba454d4e71585332ee991936ebd42269c55`（已合入 #1213）。来源是
#1213 公开评论 **7819041041**；`original-min.conf` 原样保留其缩减规则。
赋值与 echo 输入扩展既有 melon/guava 普通样例，不声称等同发现者不可用的
归档。未使用官方测试输入、网络流量、插桩或修改原版。

## 结果与设计

未修改的 3.0.17 接受原例；基线 Rust 在第 2 行拒绝，报
`invalid TX regex target`，原始结果在 before.out/before.stderr。十组接受配置
复用规则集执行 POST/GET/POST，每端 30 个事务；三组普通语法错误均拒绝。
comparison.txt 对齐加载、公开回调顺序、保留消息及 message/tag/logdata、
阶段继续、干预和事务隔离。后续已编译规则的 logdata 读取 echo/trail，Rust
公开 tx_get 断言同时检查存储字节。不声称测试真实审计日志落盘。

复用现有 PEG 目标文法，将一个正向 TX 名称正则与字面 TX 排除项编译为
TxSelected。在运算符前过滤拥有的候选快照，保留 #1213 的候选动作顺序与
最终保留投影。覆盖排除项前置、大小写、缺失、全部排除、反向插入、引号
字面键和动态元数据。原版保留排除键的引号字节，因此 !TX:'guava' 不排除
普通 guava。保留既有单选择器、整体 TX、否定/空否定、类型化正则错误及
§2.1 测试。

复合目标中未引号保护的内部竖线分支在两端均拒绝，不重新定义既有单模式
准入。多个正向项、正则排除、整体 TX 排除、计数、链/multiMatch、任意键
语法、过期/rehash 和其他复合族未证明兼容。other-family.conf 的
TX 模式加 !REQUEST_METHOD 原版接受而 Rust 仍拒绝，单独记录为
T2536-002，非一致错误控制或本次已关闭项。T2518-002 的复数动作残差保持
独立。不引入生产水果名、规则 ID 或测试专用判断，不改依赖。

原版 src/variables/tx.h 的 Tx_DictElementRegexp::evaluate 将 m_keyExclusion
交给 resolveRegularExpression，支持先筛选 TX 再求值。全部原版运行使用
/usr/local 未修改的公开头文件/库；版本、运行时、归档哈希见 environment.txt
及原始输出，客户端源为 native.cpp。

## 复现与质量

完整命令与英文版 README.md 一致：编译 native.cpp，逐个 *.conf 执行 text
模式；运行公开 Rust 示例 tx_pattern_exclusion；执行 compare.py；运行
`cargo test -p modsec --locked --test label_semantics tx_pattern_exclusion`。
保留继承的 Cargo 设置，不覆盖 RUSTFLAGS。基线使用既有 tx_pattern_order
示例加载 original-min.conf。永久回归集中于 tests/labels/tx_pattern_exclusion.rs，
可单独筛选；#1213 回归保持不变。

开发检查中新增两项分组测试及既有三项 #1213 测试通过；受影响的库、
label_semantics、phase1、collection_state、message_logging 也通过，含 §2.1
和保留的正则错误。精确最终提交的干净检出构建、测试、nightly 格式和
all-target Clippy 分别记录于 PR 作业归档，开发输出不替代最终构建证据。

无直接 unsafe、FFI、ABI、所有权或依赖修改。实际间接受影响对象为
detector.rs 的 detect_sqli、detect_xss、modsec_detect_sqli、modsec_detect_xss：
新准入的值与后续 TX.echo 可进入已编译 detector 消费者。已通知 Driver
安排独立 §6.4 和第二审查者。安全 pcre2 API 不变，该路径未识别其他项目
自写 unsafe 边界。普通功能测试不是 Safety 证据或安全/分类结论。
#1154 的裸 ARGS_NAMES 改动与此 TX 编译/过滤路径无实际重叠，不声称已测试
与尚未合入的该 PR 的交互。

## 首次发布后的主线核对

首次发布提交为 b5c849c1f4ffb753b905ee3ffb9eec5cfb16f272。随后通过 Swarm
merge_base 导入主线 2eeabec627cc0abfd80c99859902b1dd18b4c5ad，原因是 #1174
确实修改了适用消费者契约，而非仅因主线推进。净功能差异仍仅为 TX 模式
加字面排除的准入/过滤；导入的 detector 修改不是本增量新编写的实现。

#1174 将 detector.rs::modsec_detect_sqli 从三个参数改为两个；
detector_abi.c::modsec_detect_sqli 现在拥有九字节 fingerprint 数组。两个
包装函数和外部声明的借用/不保留指针描述也更新。因此上述四个间接对象
均须在同步后取得新的独立精确提交报告。对象数仍为四，但旧 SQLi 输出
指针义务不再适用。TX 选择器净差异本身没有新增项目自写 unsafe 边界。
导入的 URL_DECODE 修改由受影响库和 phase1 测试覆盖。

#1216 修改 evaluate.rs 中独立的单数 MATCHED_VAR / NAME 续链分支的标量
身份，不是 TxSelected 候选过滤。#1220 修改 nolog/auditlog 有序动作后的
普通宿主投递。现均已导入：message_logging 和 TX 公开客户端重放保护可见
读取/保留/投递；label_semantics 保护候选顺序。导入的元数据编译修改
（#1217/#1223）不改变目标文法。该集成版本重跑受影响及 workspace 检查。
功能净差异不修改依赖或锁文件。

历史 Safety 评论 #7819340406（及源代码更正 #7819356615/#7819369081）与
#7819645882 仅适用于首次发布提交。后者在其声明的普通执行范围内替代了
依赖解析失败记录 #7819536923，不能表述为新桥接/声明的测试。
#7819340406 在作用域工作线程内创建事务，另在调用方借用请求数据。
#7819645882 公开片段将 Request 和 Arc 克隆移动进工作线程，再在其中创建
和销毁 Transaction，不是转移已经创建的事务。两者都不证明实际跨线程
转移 Transaction 所有权。更正 #7819369081 的 base64 仍可见空白，需由原
作者核对记录哈希与实测源代码，本处不静默修复。保留这些限制，不将其
转换为作者提供的 Safety 放行。
