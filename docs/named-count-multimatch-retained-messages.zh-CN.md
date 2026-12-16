# 命名计数 multiMatch 轮次的保留消息

对于统计命名 `ARGS_GET:<name>` 或 `ARGS_POST:<name>` 集合的普通、非规则链 `multiMatch` 规则，求值器现在会在应用各候选对应 TX 效果时，为每个成功且不同的计数候选保留日志消息。因此动态 `logdata` 观察到有序执行中对应时点的值：`request_count.rs::named_count_multimatch_logdata_retains_each_successful_round` 中三项 guava 查询记录 `1, 2, 3`，后续 TX 复制规则观察到 `3`。这修复了先前最终状态重放造成的 `3, 3, 3`。候选转换回归还检查有序转换值及后续状态。

此修复刻意不是通用动作重放机制。状态变更 `setvar` 仍在每个成功候选处应用；普通非 setvar 动作仅在既有最终轮次槽位执行，以免凭空重复自定义/pass/log 副作用。未重放的选择器、单轮规则和规则链保留原路径。选择器无候选时不会合成初始 TX 候选；不过原生计数语义可能仍会为不存在的命名键产生候选，不能把“键缺失”误认为操作符未命中。真正的操作符未命中不会产生匹配规则消息。部分命中仅保留成功轮次消息。关闭 `multiMatch` 仍只进行一次最终比较。规则顺序及后续规则观察累计完成的 TX 状态。

范围仅限已实现的命名 GET/POST 计数 `multiMatch` 族及普通本地 pass/log 观察；不宣称自定义动作、通用动作顺序、规则链、其他计数选择器或所有错误/部分状态变体与原生一致。既有强类型错误及无候选行为未变。未改依赖、FFI 或 unsafe 代码；本变更未增加 §6.4 对象的可达性。详见 [T-1716 Gap 证据](../verification/gaps/T-1716-count-multimatch.zh-CN.md) 及 PR #892 中引用的本地配对证据。

另在当前 head `82a6c661f7f8d85f62705817c4d39f620f4f2e70` 进行了本地对照：未修改的公开 v3.0.17 与锁定依赖构建的 Rust 公开客户端使用相同的十二个 GET/POST 夹具。有序保留消息映射及 TX 映射在 108 个累计快照的 216 项断言中一致。复现源码、精确输入、允许列出的环境信息、原始 stdout/stderr、命令、比较器及局限已纳入[仅源文件的后续证据档案](../verification/gaps/ARGS-NAMES-LOG-001-followup/README.md)，原始共享 artifact 为 `f83923d4-9473-4112-afab-a56b278e4582`（SHA-256 `91eccda2fc07abb16ef956c1d0621b9f949e1ec0328f8ac2e4e3146d3c186a0c`）。证据测试源码 HEAD `82a6c661f7f8d85f62705817c4d39f620f4f2e70`，由实现者执行而非独立验证，并非修复后的引擎重跑；宿主 API 返回值及这些映射以外的行为未作等价判断。
