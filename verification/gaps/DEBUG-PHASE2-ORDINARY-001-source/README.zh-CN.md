# DEBUG-PHASE2-ORDINARY-001 — 恢复源码证据

## §5.5 身份与状态

T-1636 / PR #851 / 讨论 #6365958104。本次是参与设计者的测量，不是独立验证或审查。Rust 固定提交 **a09488ffe0153d7484e77bfb760b746310c759e0**；参照为本机未改 v3.0.17，pkg-config 为 3.0.17，运行时为 `ModSecurity v3.0.17 (Linux)`。恢复的是本次新取得的可复现证据，不是声称原来丢失的日志仍存。两个新源码公开客户端均实际编译执行，未从测试断言推测行为。限定范围未发现新语义反例；Gap 关闭仍由作者及独立审查决定。

版本/来源见 versions.txt、native-source-provenance.json、native-installed-provenance.txt、project.Cargo.lock。所查六个原生源码/头文件与官方发布归档逐字节一致，归档 SHA 与附录 A 相同。无引擎修改、插桩、仓库变更、流量、外部交互、阻断或安全测试。

## 精确输入

rules.template 取自实测提交检入的 verification/gaps/DEBUG-PHASE2-ORDINARY-001.md Apache 代码块，仅将诊断路径换为 @DEBUG_PATH@。依次为规则 731201（phase2 ARGS_GET:fruit @streq apple）、731202（phase2 REQUEST_METHOD @streq POST），均 pass,nolog，debug4，引擎 On。

包中 ordinary.conf、labels.conf、zero.conf 为实际执行的物理文件内容。每个不变配置依次传给两端；每次客户端执行前重建 0600 日志文件，全部位于同一个 0700 临时目录。labels.template 仅将 pass,nolog 改为 pass,log 并加入不同的良性 msg/logdata；zero.template 仅将原 ordinary 的 debug4 改为 debug0。

每端每配置加载一次规则集，依次新建三个事务：POST /x?fruit=apple、GET /x?fruit=pear、POST /x?fruit=apple。每事务调用一次请求头、一次请求体阶段。原生 processURI(uri,method,"1.1") 参数顺序正确。Rust 借用相同 method/URI，通过 with_argument_sources(Some(&args),None) 提供相同合成查询值。两端均不提交请求体。覆盖相同输入的新事务重复，不是同一事务重复阶段调用。

## 实测结果

*.stdout 为精确客户端输出。原生加载返回 2（规则数），URI/阶段1/阶段2 均返回 1；Rust 加载成功，阶段1/阶段2 均 Ok(Continue)。*.diagnostics 是精确筛选的普通消息体，不是广泛日志。ordinary 原生共31行，只共享21条相关消息；Rust 共12行，均相关。原生示例：

```
fruit-tx1 [4] Starting phase REQUEST_BODY. (SecRules 2)
fruit-tx1 [4] (Rule: 731201) Executing operator "StrEq" with param "apple" against ARGS_GET:fruit.
fruit-tx1 [4] Rule returned 1.
fruit-tx1 [4] (Rule: 731202) Executing operator "StrEq" with param "POST" against REQUEST_METHOD.
fruit-tx1 [4] Rule returned 1.
```

tx2 同样的操作符后均 returned 0，tx3 重复 tx1。原生事务关联来自公开 API 显式指定的 fruit-tx1/2/3，阶段来自前置 REQUEST_BODY，规则来自紧邻操作符消息；Rust 显式含事务 token、phase:2 与规则。原生仅规范化去除时间/冗余引擎/URI 前缀，[4] 与消息体精确保留。不同事务不合并。不声称任意规则通用格式，完整私有日志不入包。

ordinary 两端每事务均无保留消息，确实注册的回调均未产生 HOST 记录；不据此推断标签投递。单独 labels 执行中两端均为 tx1 保留2/回调2，tx2 为0/0，tx3 为2/2，顺序按规则。消息/数据为 apple retained/fruit data、pear retained/method data。原生独立读取公开 tx.m_rulesMessages 的 m_rule.m_ruleId、m_message、m_data，并注册 RuleMessageLogProperty 回调；Rust 独立读取 messages() 并实现 Observer::on_log_delivery。回调时打印，阶段2后另行打印保留项。这里实际观察了回调，不是凭旧测试名称推断。Rust 阶段2消息确实保留/投递，但未观察或要求 message_retained:phase:2 诊断标记。

zero 接受同样规则，阶段成功，两端日志均恰为0行。normalized.json 由实际输出生成；normalize.py 检查三组配置双方的筛选诊断序列、回调/保留计数、阶段2调用计数相同。zero 的 diagnostic_evaluations 空仅指无诊断记录，不指未求值。

## 复现

在任务镜像中解到私有临时目录，准备精确提交、/usr/local 未改参照、/opt 官方源码/归档和所录依赖：

```
chmod +x run.sh
./run.sh /path/to/exact/checkout
```

run.sh 拒绝错误提交，用 g++ -std=c++17 和 pkg-config 编译 native.cpp；用新 target 执行 cargo build -p modsec --locked；rustc --edition=2024 编译全新公开客户端 rust.rs，链接上述库及实际依赖目录。execute.py 对两端传相同物理 case.conf，每次重建私有日志；normalize.py 提取比较。不新增依赖或改锁文件。本次实际输入为 /tmp/fruit-phase2.Ums5cNzE/{ordinary,labels,zero}.conf，同目录 native/rust 可执行文件留在临时环境，不入纯源码归档。包保留可执行脚本、两端源码、精确配置、原始筛选观察与规范化结果。

## 分列检查与边界

C++ 构建通过；锁定 Rust 库构建通过；首次 Rust 客户端因 Cargo 依赖目录布局 E0463 失败，在任何执行之前修复搜索路径；修复后编译通过。六次执行通过，三组规范化比较通过。commands-actual.txt 精确记录失败/修复，最终 run.sh 已含修复。未重复行为测试。测量任务未运行测试/Clippy/格式检查。作者须保留已有永久回归 crates/modsec/tests/debug_log_level.rs::level_four_records_phase_two_ordinary_evaluation_only；本包补充而不替代回归证据。

未测同事务幂等、无效目的地/错误路径、观察器 panic、阶段1匹配回归、其他级别、审计、#843 响应重放或通用格式。既有错误/observer/sink 约束未被本次独立验证。无新依赖版本，锁文件只记录现有来源，不是新准入评估。本次离线核对了与归档一致的官方 CHANGES 中已公布公告的引用元数据，见 advisory-source-check.txt；这不是完整当前公告数据库评估，未做安全测试。原生发行许可证 Apache-2.0（LICENSE 哈希有记录），Rust 包同为 Apache-2.0。参照仅用于验证，不作生产链接；适用依赖/来源/公告检查仍由作者/审查处理。本结论仅限合成普通范围，不证明完全兼容或关闭 Gap。
