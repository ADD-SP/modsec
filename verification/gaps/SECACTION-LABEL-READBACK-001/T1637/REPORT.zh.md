# T-1637 SecAction 事件选择：双端证据

## 范围与输入

这是参与实现者的测量，不是独立复验。记录 #834 / #7760511223 与 #840 / #7761058422；此前仅原版的记录见[上级报告](../README.md)。未修改的本机 ModSecurity v3.0.17 公共 C++ 客户端与独立公共 Rust 客户端读取相同的 134 个物理规则文件及 `transactions.tsv`。原始最小例 01/02/03 与 112 个新增 action/rule × 字面量/非空宏/present-empty/未声明 × 更新/log 变体保存在 `fixtures/`。同时保留哈希清单、两端客户端源码、命令、环境、许可证/公告核对及原始 stdout/stderr。没有插桩、干预、安全测试或流量。

## 复现与实测结果

修改前 Rust 对照版本为 `0c12112705c2544e3e5970bd8668045cf10d4122`；修改后 Rust 从精确检查点 `8d5f71cb5b8b08c38f49f0d8d31ebf5bd92b6918` 导出。原版客户端由提供的 v3.0.17 安装重新构建。使用相互独立的 Cargo target：`target-before-0c121127` 和 `target-final-8d5f`；Rust 锁定、离线构建并启用 `RUSTFLAGS=-D warnings`。修改后原始结果与状态在 `raw-final/`，可复现命令及源码身份一并保存。

134 个配置均分别调用两端（268 个退出状态均为 0）；原版接受 131 个、Rust 接受 99 个。接受后依次执行 GET、POST、PATCH、GET 四个独立事务。Rust 对 32 个不支持的 update-log/nolog 配置明确报错；没有吞错。有序事件投影在 134 个整体配置中有 74 个相同（其中包括共同拒绝），这不代表完整行为兼容。

主事件结果：SecAction 已声明字面量及非空宏标签在声明前/后、重复或分段更新后仍取声明展开值；未声明时更新仍可创建事件，无更新则无主事件。独立修复后，声明为 present-empty 的 SecAction 模板有无更新均省略主事件。显式 nolog 抑制主事件，但后续普通 TX 见证仍保留。SecRule 保持差异：匹配时保留空标签事件；回归覆盖 POST 匹配与 GET 未匹配。事件 ID 有序，最后一个新 GET 无事务状态泄漏。80 个核心变体的直接主事件投影（存在性与标签）均与原版一致。全体 134 配置中只有 74 个整体有序事件投影相同，差异在其他事件字段/元数据；`RULE:msg` 元数据/TX 行为属于 #845 / T1626，本任务未改动。

## 回归与分类

永久 Rust 测试：`cargo test -p modsec --test action_update --locked`，覆盖 SecAction 声明字面量更新优先级、present-empty 无更新/有更新、SecRule 匹配/未匹配及未声明更新创建消息。普通的 update log/nolog 不支持行为仍明确报错（`malformed_or_unsupported_update_is_rejected`）；本任务不扩展解析能力。原版/Rust 原始输出、原例与新变体、有序 ID 及新事务均留存供后续 §5.5 独立复验。本证据仅涉及事件选择，不表示 Gap 已关闭或已完成独立审查。

双语清单：[English](../README.md#t-1637-event-selection-follow-up) | [中文](../README.zh.md#t-1637-event-selection-follow-up)。

客户端精确构建/运行命令见 [commands-after.txt](commands-after.txt)。最终检查点的工程检查也在其中单独记录；不声称完成官方/CRS、随机、覆盖率、性能或 unsafe 验收。

## 动作更新日志行为后续（PR #864）

上文保留的双端观测显示：SecAction 的 `log`/`nolog` 动作更新不会改变其声明的事件保留行为，更新的 `logdata` 也不会替换 SecAction 声明的事件数据。因此引擎修正为仅对普通 SecRule 目标应用这些控制；SecAction 仍接受有限语法，但保留自身声明值。永久回归现覆盖两种指令顺序下的 `log` 与 `nolog`、已声明事件数据、普通 SecRule 控制行为，以及带参数 `log`/`nolog` 的强类型拒绝。在此检查点，`cargo test -p modsec --test action_update --locked` 的 38 项测试全部通过；全目标 Clippy 与 nightly fmt 检查通过。此检出无法重跑修复后双端对照：`prepare-after.sh` 因证据包缺少 `Cargo.lock.before` 和 `rust.rs` 而失败。因此本节记录实测依据及本地回归，不代表新的修复后双端结果或独立复验，也不声称宿主回调或审计接收端覆盖。
