# 普通文本字段名投影：T-2565

## 范围与观察

固定使用已分配的集成 A2
`edc150fff08b023144f65b0ad53e58c794a5eb8b`，而不是移动的 main。
全新正确编码的内存 multipart 文本字段，显式
`SecRequestBodyAccess On`、引擎 On、审计 Off、普通 pass/log 规则。
基准是安装的未修改 ModSecurity 3.0.17，通过
`pkg-config --modversion modsecurity` 和 `ModSecurity::whoAmI()` 核实。
没有流量、上传、插桩、历史测试集输入、策略、关闭访问的行为或模式选择调查。

A2 仍有原差异。新最小输入为 `mint=green, sage=`：
阶段 2/3/5 的裸 MULTIPART_NAME 在 Rust 选择 mint / MULTIPART_NAME，
原版选择 sage / MULTIPART_NAME:sage。双方加载和执行成功。
四字段输入也有差异（原版 rose，Rust mint）。
字面量 mint/sage、裸及带键宏、相邻 ARGS_POST_NAMES 裸及字面量观察
在 A2 已一致。因此原 ARGS_POST_NAMES 观察在本次新测试范围内不再是残差；
原证据仍保留。

## 根因与修改

求值器遗漏了裸 MULTIPART_NAME 的既有参数名物理标识构造和单数
字典分组投影。复用既有投影，不改变变量解析、候选值/操作符遍历、
类型化 getter 顺序、宏读取、依赖或已有分组函数。
重复输入 mint、sage、mint 选择 sage，区分首次出现的字典组顺序和
简单选择最后一个物理字段。单个空值 sage 验证普通集合边界。
永久测试中的缺失字面量选择器不产生消息。

永久安全 API 回归位于既有 request_body_contracts 测试目标：
`multipart_names::all_match_text_name_projection_retains_group_identity_and_host_order`。
检查三个阶段、消息顺序/值/名称/宏、缺失名称、物理 getter 名值顺序、
重复及空值、规则集复用及新事务隔离。#1230 的已有回归和 getter 均保留。

## 复现与证据

在仓库根目录执行英文报告列出的相同命令。
脚本、完整规则和输入在本目录，无规范化。
四种输入各运行两个新事务，共比较 108 条有序消息，同时核对保留的原版输出。
Rust 各阶段返回 Continue，原版返回成功（1）。日志经公开 API 读取，
没有阻断动作。
`baseline.rust.stdout` 与 `reduced.baseline.rust.stdout` 是修改前
A2 的真实输出。原版及修复后的输出分别保留为 native 和 fixed.rust 文件。
最小输入的基线运行临时恢复精确的 A2 求值器，随后立即恢复修复代码。

作者本地对照 108/108 消息一致；分组定向测试 3 项通过，§2.1 一项通过。
精确 head 干净检出检查单独记录于 PR/作业证据，不由开发测试推定。
工具为 rustc 1.100.1 (20ddd0171 2026-11-25)、cargo 1.100.1、
rustfmt 1.12.0-nightly (cb1dc3302d 2026-12-11)、C++ 14.2.0。
保留继承的 Cargo 配置，所有 Cargo 命令使用锁文件。

## 限制及安全影响范围

这是作者证据，不是独立确认或完整 multipart 兼容性结论。
模式选择器、链、multiMatch、上传和其他集合/动作未覆盖，仍保持开放。
未新增或更改生产 FFI/unsafe 对象、契约、所有权、生命周期、并发或依赖。
没有间接受影响的 §6.4 对象：匹配后的元数据投影使用已有安全 Vec/索引操作，
操作符输入与 FFI 调用序列不变。不以普通证据替代 Safety 验证。
