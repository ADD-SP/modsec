# 显式普通 POST 回调对照（T-2519）

这是作者侧证据，不是独立复验。仅复现 PR #1205 评论 #7817786614 的**第二个残余问题**。
主输入 `inputs/p1-noaudit.conf` 是原例的单条显式规则：POST，id 315210，phase 1，
pass，log，noauditlog，消息 `ordinary basket`，logdata `papaya`。**没有继承的默认动作**。
相邻对照覆盖 phase 2、单独 log、逆序动作；同一规则集依次处理 GET/POST/GET，标签不变。

## 结果和设计

基准为未修改的 v3.0.17。`evidence/versions.txt` 记录发行包校验和、运行时/编译器版本，
并核对了 487 个发行源码/头文件未修改。分别测量默认 `setServerLogCb(callback)` 文本注册和
显式 `RuleMessageLogProperty` 注册。log,noauditlog 的两种回调均为空，公开事务消息向量也为空。
单独 log 和 noauditlog,log 在所选阶段的 POST 上各产生一次回调及一条向量记录。
GET 均为空，阶段返回 1。没有插桩、审计渲染、审计输出或审计接收器调用。

Rust 修复前版本：`0d5f20a27244565e12512e84fd579a746e9b4f8e`。
生产修复后版本：`902bb5892cf3fea901ab4edf7339f77bd59c5ad8`。
此前 `Observer::on_log_delivery` 会对主例发出事件，而 `retained_messages()` 已经为空。
所以**回调差异是真实的，不是原生回调注册或适配器故障；所称保留差异则比较了不同接口**。
旧版 `messages()` 有意保留该记录，不是原生事务向量的对应接口。

修复仅让普通非链规则的 Observer 投递检查已有的有序投递门控。不改变记录构造、两种消息视图、
`on_message`、审计标志/相关性/选择/投递、规则链路径或干预。不按方法、ID、标签或夹具特判。
保留已有断言，没有依赖变化，没有直接或间接受影响的 §6.4 unsafe 对象。

六种配置各含三个事务，每种原生回调模式及每个 Rust 版本均测量 36 个阶段快照。
`comparison.json` 表明修复后回调计数、原生兼容保留计数及结构化记录 ID/字面字段一致；
旧视图计数不变。修复前两个 noaudit 对照中共有三个累计阶段快照不同。
原始输出保留关联及顺序；默认文本格式（含非确定性事务 ID）不逐字节比较。
仅将原生返回 1 映射为 Rust Continue，无其他规范化。

## 复现及检查

在所需版本的干净检出上，沿用 Cargo 设置：

```sh
verification/ordinary-explicit-pass/run.sh /tmp/ordinary-explicit-rerun
cargo test -p modsec --test message_logging --locked
```

脚本通过 pkg-config 编译未修改的原生客户端和 Rust 公开接口示例，读取相同的六个文件，
核对通道计数及固定字面字段。修复前原始输出保留，不在修复后运行中重新生成。
分组永久回归还检查阶段/序号关联、旧视图保留及事务隔离；现有套件覆盖空值、非法输入和正常路径。
初始回归确实失败，原始日志已保存。初次修复后的共享套件通过 205 个测试；最终精确版本的
构建、测试、格式和 Clippy 结果在 PR 分别记录。

## 边界

仅为离线普通合成功能 QA，不是官方测试、安全测试或完整回调兼容性结论。
不需要继承默认动作即可隔离这个显式规则残余问题；旧继承夹具不能替代本次复现。
不宣称覆盖 nolog,auditlog 回调、规则链、干预消息、阶段 3–5 或任何审计行为。
尤其 `message_visibility()` 标志不能证明真实回调执行；本次分别实测回调和两种消息视图。
Gap ORDINARY-EXPLICIT-CALLBACK-2519 保持开放，等待独立集成确认。
第一个残余问题（所选 TX 排序）及数字元数据不在本任务范围内。
