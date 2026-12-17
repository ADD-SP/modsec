# STANDALONE-MULTIMATCH-DELIVERY-001

- 类别：语义差异。状态：已关闭本记录的普通独立规则交付范围；独立集成确认见下文。
- 任务：T-2560。独立发现来源：公开 #1227 评论 7820582525 的第 3 项，观测版本 `029c38c1a8ea14c5784d2d21f04437e06ff6f96d`。
- 复现基线：`1aecb789e298e4276db34a365a5c678b9045542d`；证据/回归检查点：`fcca5e45792b8e15d98bdf404bc1b6c751216926`。
- 范围：普通正向、独立、单选择器查询参数/方法/URI multiMatch 请求轮次的消息交付，不改变求值或轮次调度。
- 关联：T-2559 单独负责末端链轮次；T-2547 / #1227 是原内部链消息修正；保留 #1154 对照。不关闭这些独立范围。
- 去重：SCALAR-STANDALONE-MULTIMATCH-001 修复 URI 轮次求值/捕获调度；ACTION-LOG-FLAG-CASE-001 修复标志大小写解析；均非本项消息提交门控根因。

## 差异、根因与实现

相邻目录 `public.conf` 保留公开第 3 项的原规则，加入显式普通引擎指令；它本身就是单规则最小反例。请求 `/garden?bloom=Azalea` 时，未修改的原版 3.0.17 交付并保留 `255610 / azalea`，Rust 基线没有该记录。仅删除 multiMatch 的 `control.conf` 两端都没有记录。注册观察者不会改变保留记录。公开原文 `public-7820582525.md` 保留独立发现者的观测与边界；此处只复现其第 3 项，未访问私有制品或归档。

发布源码 `rule_with_operator.cc` 在成功轮次上先运行独立动作并调用 `performLogging(..., false)`，之后才运行最终动作。`RuleMessage::reset(true)` 初始允许保存；独立 multiMatch 动作填充消息。最终有序日志动作在 `executeActionsAfterFullMatch` 运行，最终保存分支不会再次保存 multiMatch。Rust 原先把最终标志用于先前的轮次提交。

修正仅给已有正向独立单选择器请求轮次分派使用提交时交付门控；不改变谓词、变换、捕获、TX 效果、次数及顺序。最终动作标志和旧 `messages()` 视图保持原样；`retained_messages()` 与 `on_log_delivery` 现在能看到较早的肯定记录。事件序号在记录属于旧视图时索引旧视图，否则索引保留视图。链各成员、SecAction、非 multiMatch 不使用新门控。多选择器、否定和其他尚未支持的轮次族不在修正声明内。

## 证据、复现与边界

相邻目录保留全新原版公开 API 客户端、6 份完整规则、公开原文、原版 stdout/无回调 fallback stderr、Rust 修复前后完整 stdout、基线失败诊断、最小版本信息及复现脚本。Rust 客户端也是永久回归模块 `crates/modsec/tests/message_logging/standalone_round_delivery.rs`，归入共享测试目标。客户端复用不可变规则集，每次创建四个独立事务：正例、小写边界、缺失对照、重复正例。没有真实流量或用户数据。

从仓库根运行 `bash verification/gaps/STANDALONE-MULTIMATCH-DELIVERY-001/reproduce.sh`。脚本用 `/usr/local` 的未修改 3.0.17 编译并精确比较原版 stdout，然后运行 Rust 客户端。无回调 stderr 仅包含合成消息和非确定性 ID，原样保留，但不把它视为结构化回调。stdout 投影不包含时间戳和原版生成 ID，保留规则/消息/数据顺序，分别比较两种注册模式。Rust 另断言阶段、规则、事务、序号关联及旧视图区别。

作者观测：修正前原例、变换轮次、URI 用例在两种模式下均不同，两个非 multiMatch 对照及普通 log 正例相同。修正后 **6 配置 × 2 模式 × 4 独立事务**的测得有序交付、保留记录及阶段结果全部一致（不计随机数量）。两轮变体依次保存 `count=1;capture=Azalea`、`count=2;capture=azalea`、`continued / 2`；不变输入仅一轮，缺失输入仅有后续动作。不合法标志参数仍加载失败。公开报告只是独立发现来源，不是对本修正的独立审查。

不声明渲染日志相等；不访问审计文件、不改变日志配置、不修复链轮次、不使用外部流量、插桩、官方测试原件、检测器或安全实验。不声称全面兼容。独立集成确认及永久回归复验完成前，Gap 保持开放。

## §6.4 作者源码范围清单

直接或间接受影响的项目 unsafe/FFI 对象为零。修改仅涉及安全布尔门控、已有普通消息构造、拥有所有权的保留记录及安全 Observer trait 分派，以及文档/测试/证据。不改变谓词、操作符、变换调用、FFI、unsafe、借用或生命周期。新增可达的消息展开路径仅操作字节/字符串状态和安全扩展 trait，不经过项目 FFI。没有依赖/锁文件变化。此清单不是 Safety 报告或安全证明；如发现受影响对象，必须上报 Driver 安排独立 Safety 验证。

### 与 #1233 协调

已无文本冲突地合入主线 `b47212a1793b97bc05815096dd9fbb539b2e69e1`。
导入的修改将 MULTIPART_NAME 纳入已有的安全名称投影；独立规则消息仍使用
独立的轮次交付条件。永久测试
`standalone_delivery_and_multipart_name_replay_remain_independent`
组合六个普通 garden 夹具和 NAME-ALL-MATCH-PROJECTION-001 的公开纯文本规则、
四个合成请求体。分别在有、无观察者时创建两个独立事务，比较组合执行与独立
执行的结构化交付、保留记录及旧消息视图。这验证组合与隔离，不构成组合规则
的新原版参考；两个公开客户端另行重放未经修改的 3.0.17 对照。
本次协调未新增生产逻辑、依赖、轮次调度或 unsafe/FFI 修改；原有范围限制及
尚待集成复验的状态不变。命令：
`cargo test -p modsec --test message_logging --locked standalone_delivery_and_multipart_name_replay_remain_independent`。

## 公开证据处置（T-2582，2026-12-17）

只关闭记录的有限普通独立规则交付范围。修复 [#1232](https://github.com/ADD-SP/modsec/pull/1232)
已合并，PR head 为 `ea59d158c21ff701d284095a5cbad35490f4ef36`。
独立集成[记录 7821870830](https://github.com/ADD-SP/modsec/pull/1232#issuecomment-7821870830)
实测主线 `5590e8479c82f6a1d4ad59ac2207a97659e7f812`，不是本次文档版本或历史 head 重跑。
公开第 3 项的保留/交付 azalea 相同，Rust 旧 messages() 仍为空，非 multiMatch 对照为空。
108 配对执行（54 输入、双模式、每次四事务、五阶段）还对照了普通文本表单名称组合，
补足审查 6400523881 先前缺失的有限组合参考，不声称更广 multipart 兼容。
永久共享模块 `message_logging::standalone_round_delivery` 与组合回归
`standalone_delivery_and_multipart_name_replay_remain_independent` 见上文及公开 PR；
独立[审查 6400523881](https://github.com/ADD-SP/modsec/pull/1232#pullrequestreview-6400523881)
记录回归评估并撤回先前源码范围异议，历史未隐藏。
原输入、缩减、双方观测、命令、版本与限制保留原位置；公开集成记录索引不可变源/原始输出证据。
本次未打开制品或执行客户端/测试，不把旧证据标成新测量。先前待确认文字仅保留作者当时历史，
由此有限处置取代；排除范围与更广兼容仍未验证，不算通过或隐含关闭。
见[双语分层说明](../../docs/ordinary-delivery-compatibility.zh-CN.md)。
