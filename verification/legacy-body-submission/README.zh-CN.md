# 已借用请求体的显式提交（T-2911）

## 设计与用户契约

`Transaction::submit_attached_request_body()` 对构造、`set_request_body`、
`attach_request_body` 或分段完成时已借用的完整请求体应用与
`submit_request_body` 相同的单块追加策略。返回 `RequestBodySubmission`
时尚未执行处理器或第二阶段规则。这补齐缺失的宿主操作，不会把旧附件
静默解释为提交，也不会修改旧组合阶段调用的结果。无需流式输入；
`set_request_body` 原有生命周期限制不变。

```rust
use modsec::{Engine, Request};
let rules = Engine.load("SecRuleEngine On\nSecRequestBodyLimit 3\nSecRequestBodyLimitAction Reject\n")?;
let bytes = Vec::from(&b"pear"[..]);
let mut tx = rules.transaction(Request::new("POST").with_request_body(&bytes));
tx.process_request_headers()?;
let submitted = tx.submit_attached_request_body()?;
assert_eq!(submitted.intervention_status, Some(403));
// 通常应在此停止；只有宿主明确决定继续，才调用 process_request_body。
# Ok::<(), Box<dyn std::error::Error>>(())
```

Reject 丢弃超限完整块，ProcessPartial 借用受限前缀；输入错误独立于处理器错误，
在后续阶段保留。不必复制；空附件与无附件不同。类型化错误区分无附件、
请求头未处理、重复提交及过晚/终止调用。错误不修改请求体或策略状态。
追加会话的附件会标记为已提交，防止再次提交清除历史超限；其保留算法和
其他生命周期不变。

## 证据与复现

初始检出 `72a6711b58d7353cdafdbf7d7ab3dac61b101c69`；刷新并集成任务基线
`e004aee19701ef9de863d23c588474fc4e8ffa43`；生产实现
`375e458826bdb0751208b243f129b9c6d09d53d5`。已与 #1395 设计者核对，无实现
重叠；集成基线包含 #1395，未重复实现多块接口。

* `baseline.rs`、`baseline-72a6711.raw` 和构建日志是初始检出的真实干净锁定离线
  执行，并非重建推测。三种附件来源调用原提交接口均返回 AlreadyPresent；
  组合阶段返回 403，不写第二阶段 TX。`baseline-current.raw` 证明旧行为仍保留。
* 原生匹配序列为请求头、追加、消费干预、显式第二阶段、响应头、日志。
  `results/reject.native.raw` 中 beyond-whole 使用 `bananaaaa`、普通限制 8：
  追加返回 403 且保留零字节，后续空请求体规则及 TX 读取实际执行。
* `bash verification/legacy-body-submission/run.sh` 真实构建和执行两端，共 100
  次配对（五种空/小/边界/超限/新事务输入、七种配置、三种附件来源；严格 set
  不支持 Off，因此明确不调用该组合）。所选观察全部一致，不声称重复配置/
  来源是唯一随机用例。原生原始记录另含分块输入，比较器只选择五个单块用例。
* `results/` 保存完整配置、输入、原始输出、比较及允许记录的版本信息。原生使用
  未改动的 `request-reject-phase/native.cpp` 和本地原版 v3.0.17，无预言机插桩。
* 比较追加返回、保留长度、干预状态、阶段返回、顺序规则 ID/消息及累计消息数。
  原生拒绝消息通过 intervention.log 返回，放行消息通过回调返回；Rust messages()
  保留两者。比较器合并这两个消息通道计数，不删除规则消息；不比较时间、随机 ID
  和原生说明文字。已知答案及故障控制验证缺失调用、损坏状态、无输出与干预消息归一化。
* 保留了最初的工具编译失败及回调计数遗漏干预消息导致的误报。修正后通过，
  未为隐藏差异修改引擎或上游预期。

永久分组回归命令：
`CARGO_NET_OFFLINE=true cargo test -p modsec --test request_body_contracts --locked attached_submission`。
三个测试覆盖正常、边界、错误、所有支持的附件来源、模式、访问开关、合法非静态
借用、过晚调用、重复提交、追加接口共存、阶段拒绝 418 与追加 403 的区别以及新事务。
原有 reject_submission 四项也通过。广泛回归、干净构建、Clippy、nightly 格式及覆盖率
按实际执行分别记录；待执行不计通过。

## 范围与质量限制

快速迭代，尚未满足 §2.2。REQUEST-BODY-REJECT-PHASE-001 仍为 PARTIAL，不自行关闭。
未消费干预的顺序、任意处理器一致性、磁盘/文件输入及增量处理器解析不在本次范围。
原生没有 Rust 附件接口：宿主暂存不等于原生追加，新显式提交才是匹配阶段。
旧组合接口保留 403 行为。合并前需要独立复验及 Safety。

没有依赖版本或 Cargo.lock 修改（§6.2 没有新增直接、传递、构建、开发版本需查年龄）。
没有 unsafe/FFI 实现或契约修改；verification.json 逐项列出 §6.4 间接受影响候选对象，
独立结论须对应被审查 head。不声称安全证明。覆盖率门槛最终验收时强制，本次不声称达标。
