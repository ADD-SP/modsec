# 普通正向 TX 联合选择（T-2581）

来源：#1191 评论 7822082676；指定基线
e5e2147632c78517bb7d7f36f9da2c1a0a6cc5d9。
复用已确认的原始 native 加载证据，不重复执行旧材料。#1240 不在修改范围内。

沿用生成式目标语法，按源顺序编译字面量和名称模式，不去重。
字面量不区分大小写查找但保留查询拼写；模式保留存储拼写和原有遍历。
动作前固定候选，单字面量路径不变。无依赖、公开 API、FFI 或 unsafe 修改。

8 个新合成水果配置，各 POST/GET/POST，共每端 24 个事务。
native 和最终 Rust 均接受，继续执行；native 无干预。第 1、2、5 阶段
保留消息和 logdata 顺序一致。native 回调与保留记录一致；Rust 另断言
TX 轨迹和事务隔离。不声明 Rust 回调时机、审计文件、multiMatch、
链、任意联合语法或完整兼容。未执行检测器、安全检查、外部流量或插桩。

before.out 是未修改基线的初始诊断，8 个配置均在第 3 行拒绝。
诊断循环继续而显示测试通过，这不是兼容成功。before-inputs 保存当时
4 行输入；最终输入只在末尾追加第 2、5 阶段读回。永久测试必须加载成功。
.native.out 来自最终输入的新公开接口执行。compare.py 比较有序保留记录，
并另行检查 native 回调。命令见英文版；版本为 native/pkg-config 3.0.17、
rustc/cargo 1.100.1、rustfmt 1.12.0-nightly。使用继承的构建设置和锁定依赖。
原版安装来源复用 #1221 的适用公开集成收据，未修改官方源码或库。
构建、定向回归、Clippy、格式检查在 PR 按版本分别记录。

直接修改均为安全 Rust。间接受影响对象为 detector::detect_sqli、
detector::modsec_detect_sqli、detector::detect_xss、
detector::modsec_detect_xss；已通知 Driver。普通功能证据不替代专项结论。
