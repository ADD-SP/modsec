# T-1637 SecAction 事件选择：双端证据

## 范围与输入

这是参与实现者的测量，不是独立复验。记录 #834 / #7760511223 与 #840 / #7761058422；此前仅原版的记录见[上级报告](../README.md)。未修改的本机 ModSecurity v3.0.17 公共 C++ 客户端与独立公共 Rust 客户端读取相同的 134 个物理规则文件及 `transactions.tsv`。原始最小例 01/02/03 与 112 个新增 action/rule × 字面量/非空宏/present-empty/未声明 × 更新/log 变体保存在 `fixtures/`。同时保留哈希清单、两端客户端源码、命令、环境、许可证/公告核对及原始 stdout/stderr。没有插桩、干预、安全测试或流量。

## 复现与实测结果

修改前 Rust 对照版本为 `0c12112705c2544e3e5970bd8668045cf10d4122`；修改后 Rust 从精确检查点 `8d5f71cb5b8b08c38f49f0d8d31ebf5bd92b6918` 导出。原版客户端由提供的 v3.0.17 安装重新构建。使用相互独立的 Cargo target：`target-before-0c121127` 和 `target-final-8d5f`；Rust 锁定、离线构建并启用 `RUSTFLAGS=-D warnings`。修改后原始结果与状态在 `raw-final/`，可复现命令及源码身份一并保存。

PR #864 前的对照中，134 个配置均分别调用两端（268 个退出状态均为 0）；原版接受 131 个、Rust 接受 99 个。接受后依次执行 GET、POST、PATCH、GET 四个独立事务。Rust 对 32 个当时不支持的 update-log/nolog 配置明确报错。有序事件投影在 134 个整体配置中有 74 个相同（其中包括共同拒绝），这不代表完整行为兼容。新的精确修复后结果见下文。

主事件结果：SecAction 已声明字面量及非空宏标签在声明前/后、重复或分段更新后仍取声明展开值；未声明时更新仍可创建事件，无更新则无主事件。独立修复后，声明为 present-empty 的 SecAction 模板有无更新均省略主事件。显式 nolog 抑制主事件，但后续普通 TX 见证仍保留。SecRule 保持差异：匹配时保留空标签事件；回归覆盖 POST 匹配与 GET 未匹配。事件 ID 有序，最后一个新 GET 无事务状态泄漏。80 个核心变体的直接主事件投影（存在性与标签）均与原版一致。全体 134 配置中只有 74 个整体有序事件投影相同，差异在其他事件字段/元数据；`RULE:msg` 元数据/TX 行为属于 #845 / T1626，本任务未改动。

## 回归与分类

永久 Rust 测试：`cargo test -p modsec --test action_update --locked`，覆盖 SecAction 声明字面量更新优先级、present-empty 无更新/有更新、SecRule 匹配/未匹配、未声明更新创建消息及下文所述的有限控制。其他不支持的动作更新仍明确拒绝；带参数 `log`/`nolog` 有强类型拒绝测试。原版/Rust 原始输出、原例与新变体、有序 ID 及新事务均留存供后续 §5.5 独立复验。本证据为作者证据，不表示 Gap 已关闭或已完成独立审查。

双语清单：[English](../README.md#t-1637-event-selection-follow-up) | [中文](../README.zh.md#t-1637-event-selection-follow-up)。

客户端精确构建/运行命令见 [commands-after.txt](commands-after.txt)。最终检查点的工程检查也在其中单独记录；不声称完成官方/CRS、随机、覆盖率、性能或 unsafe 验收。

## 动作更新日志行为后续（PR #864）

双端观测显示：SecAction 与 SecRule 显式声明的 `log`/`nolog` 均优先于动作更新。未显式声明日志动作时，更新可改变默认日志行为。显式声明的 `logdata` 优先；未声明时更新可提供事件数据。引擎保留这些区别。永久回归覆盖两种指令顺序、显式与默认日志设置、声明与更新事件数据、SecRule 控制，以及带参数 `log`/`nolog` 的强类型拒绝。

### 修复后精确双端运行

最初尝试旧版 `prepare-after.sh` 因缺少 `Cargo.lock.before` 和 `rust.rs` 失败。现有可复现替代方案会在本地归档精确修复后源码检查点 `11519384784a898bd79ba2a4f6c78c37b934000b`，使用已提交的公共 Rust 客户端 `rust-initial.rs`。`paired-pr864.sh` 在独立 `target-final-115193` 目录中以 `RUSTFLAGS=-D warnings` 锁定离线构建；重建链接未修改的本机原版 v3.0.17 客户端后，两端对相同的 334 个物理配置及有序 GET/POST/PATCH/GET 事务运行（包括原 134 个文件和来自参与者证据包 64ad7736-3343-4923-bac1-464b1cbe481d、SHA-256 为 a8f6d5037ac34f0afb18d6d404e18512c38cd13cb08cb22295d5f4662952d55d 的 200 个缩减变体；原 134 输入逐字节一致）。精确命令、环境、源码/输入哈希、二进制哈希、全部 stdout/stderr/状态及有序比较保存在 `commands-pr864.txt`、`environment-final-pr864.txt`、`input-final-pr864.sha256`、`raw-final-334-115193.sha256`、`raw-final-334-115193/`、`comparison-334-final-pr864.tsv` 和 `ordered-observations-334-final-pr864.json`。

实测：两端均接受 134 个配置中的 131 个，并拒绝相同的另 3 个；两端各运行 524 个有序事务，268 次进程调用全部以 0 退出，134 个配置级保留事件投影全部相同。包括 SecAction 显式/默认日志与 logdata 优先级及 SecRule 显式/默认控制。比较范围仅限这些合成夹具中公共客户端观察到的加载状态与消息记录；不证明一般引擎等价、实际回调送达或审计接收端覆盖。未使用插桩或实时流量。该检查点的 workspace 构建/测试、全目标 Clippy 与 nightly fmt 结果列于 `commands-pr864.txt`；不声称官方/CRS、随机、性能、覆盖率或 unsafe 验收。


### 参与设计者 3998 的证据归档

已将获准提供的原始归档 [`participating-3998-774a994c.tar.gz`](participating-3998-774a994c.tar.gz) 保存在本目录，SHA-256 为 `64d1e4388f8ad486b0cebb06acac78b4b25448b5f3590a5db3edb46dda82e1e6`（artifact `774a994c-5ea3-4ab7-99a3-94b07cae284f`）。其中 `current-115193/` 报告、物理夹具、原始 stdout/stderr/状态、顺序比较和重放源码记录了参与者的 334 案例结果：接受 262、拒绝 72，334 个顺序投影全部相同；每端执行 1,048 笔事务。归档分别记录 2,525 条保留消息、2,525 条实际送达回调记录及公开 TX 读取；这些是独立观测通道，不代表审计 sink 覆盖。归档还含先前比较材料。这是参与实现者证据，不是独立验证。归档仅使用本地合成水果标签 pass/log 输入；未使用实时流量、插桩或安全测试。确切范围、规范化方法和局限见归档报告及命令。
