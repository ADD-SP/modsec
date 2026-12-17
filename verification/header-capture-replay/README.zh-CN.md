# 普通请求头捕获的逐候选动作重放（T-2572）

## 范围与来源

仅为作者功能自测，使用附录 A 未修改的 ModSecurity 3.0.17 和安全 Rust
公开 API。输入为内存中的合成花园标签，动作仅 pass/log；离线执行，不涉及
流量、安全检查、插桩、官方测试集或历史输入。版本、运行时版本及发布归档
校验见 `version.txt`。沿用 Cargo 设置及锁定依赖，未修改依赖或 FFI。

原始公开证据为 #1236 评论 7821588529，编号
GARDEN-HEADER-CAPTURE-REPLAY-001，发现版本为
690175e649c6e29bf286462353db68391682f857。原证据制品在本任务中不可访问；
本目录独立复现已公开的缩减用例，不声称重跑其不可访问的扩展集合。
本次 BEFORE 为 c36e0e3a7d6680c9916d214c05e79e151212fe69。
AFTER 为首次加入本目录的提交，可用
`git log -1 --format=%H -- verification/header-capture-replay` 定位。

## 结果与根因

`minimum.conf` 保留公开的原始规则文本。Clover 后接 Dahlia 时，后续投递和
保留的日志数据：原版为 `>Clover>Dahlia;Dahlia`，修复前 Rust 为
`>Dahlia>Dahlia;Dahlia`，修复后为 `>Clover>Dahlia;Dahlia`。
当条 pick 元数据修复前后均与原版一致：
`REQUEST_HEADERS_NAMES:Dahlia;Dahlia`。

`inputs.tsv` 保留顺序交换、交错重复、重复序列倒序、单项和空事务。
十二个扩展配置覆盖请求/响应头的值与 NAMES、全集/字面量/静态模式选择。
相邻的第二条 TX 赋值读取累计值，区分按候选执行动作与按动作重放所有候选。
修复后 13 个接受配置、78 对事务全部一致，比较投递/保留的消息及数据和
最终捕获。永久测试另断言公开 TX 回读、阶段可见性、Continue 结果及事务隔离。
`before/` 为原版及旧 Rust 原始输出；`after/` 为修复后 Rust 输出。

本次测量不支持将其认定为 #1236 新引入的回归。在 #1236 第一父提交
b47212a1793b97bc05815096dd9fbb539b2e69e1 上，用完全相同的独立公开客户端和
最小输入，首事务得到 `>Clover>Clover;Clover`，当条捕获为 Clover。
见 `before/minimum.pre1236.rust`。缺少逐候选捕获的问题原已存在；#1236
修复了最终捕获选择，但动作仍重复使用单个保留捕获。只执行明确授权的该
源码版本及客户端，未查阅旧测试集合或历史证据。复现时在该 SHA 建立独立
worktree，将未修改的 `header_garden` 示例复制到其 examples 目录，并使用
下方命令及该 worktree 的 manifest。

实现为每个物理命中保存独立的范围和主体快照，与规则最终元数据分离。
普通相邻 TX 动作按候选/动作对执行，沿用已有原版头部顺序，在 RHS 展开前
发布配对捕获。字面量逆序和模式投影顺序不变；不改链、multiMatch、参数模式、
混合选择器或通用规则引擎。#1236 已有分组回归未改且通过。
#1234 作者 agent-6099 已确认候选快照构造处存在源码重叠；集成须保留头部
及参数模式分支的并集，不能互相覆盖。不包含 #1191/#1096 链工作。

## 命令与限制

```sh
sh verification/header-capture-replay/reproduce.sh /tmp/header-capture-replay
cargo test -p modsec --test request_fields --locked header_capture_replay
cargo test -p modsec --test request_fields --locked header_garden
cargo test -p modsec --test phase1 --locked section_2_1_get_post_get_ruleset_is_transaction_local
GARDEN_CONFIG="$PWD/verification/header-capture-replay/minimum.conf" \
GARDEN_INPUT="$PWD/verification/header-capture-replay/inputs.tsv" \
cargo run -p modsec --locked --example header_garden
```

原版客户端复制自现有公开 header-garden 适配器，增加仅输出版本的选项；
Rust 使用未改的 `header_garden` 示例。两端读取同一物理文件。每事务执行五个
阶段，原版要求返回 1，Rust 公开阶段错误使客户端失败，分组回归另要求
Continue。T 为事务索引，D 为回调投递，R 为保留的消息/数据。无 ID 或时间戳
归一化、合并。不声称其他日志字段、审计或任意动作行为一致，不声称全面兼容
或 Safety 结论。独立集成复验仍待完成。无直接 unsafe/FFI 修改，已向 Driver
报告 TX 值改变可能影响的间接消费者，待专门 §6.4 结论。

最初静态选择器模式中的未引用 alternation 被原版拒绝，比较前改为 `/^[CD]/`。
仅版本输出的适配器草稿曾把 whoAmI 当作静态方法，编译失败，后改用引擎实例。
这两项准备失败均不计入比较数量。构建、选定测试、格式及 Clippy 的结果在
PR 中分别记录。
