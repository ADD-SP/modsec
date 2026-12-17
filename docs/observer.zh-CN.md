# 阶段观察器

`RuleSet::with_phase_observer` 注册同步 `Observer`。事件报告事务阶段 1–5（请求头、请求体、响应头、响应体和日志）的开始与完成，包括响应体提前返回和日志错误。完成结果为 `Continue`、`Intervene` 或 `Error`。每次请求头 API 调用都会成对报告开始与完成，包括重复调用以及因先前求值失败而被拒绝的调用。重复请求头调用仍返回既有 API 结果 `Continue`（即使先前已拒绝），并报告 `Continue`；不会重新求值规则，也不会重复发布规则、消息或赋值事件。先前失败后的调用仍返回既有 `PreviousExecutionFailed` 错误，并报告 `Error`。事件遵循处理顺序，不包含请求、响应、规则或日志内容。

观察器会收到第 1–5 阶段（包括 `SecAction`）中实际求值普通规则的现有 `RuleEvent` 回调。也可实现 `on_rule_context` 接收 `RuleObservation`，它在不改变原载荷的情况下附带阶段和进程内 `transaction_id`。该令牌用于关联共享同一观察器的交错事务回调，不是持久/请求标识，也不含请求数据。每次阶段调用中，每条符合条件的顶层规则至多产生一个事件。未匹配事件在谓词求值后发出；匹配事件在动作结束后发出；拒绝事件在返回干预前发出。被阶段过滤、移除、skip/skipAfter 或先前拒绝跳过的规则不产生事件。条件、操作符或动作错误不会报告已完成的逐规则结果。规则链仅报告顶层规则结果，不包括各链环节。`skip`/`skipAfter` 和移除会抑制被跳过规则的事件。规则事件不会报告宿主状态变更；有限的宿主附加摘要见下文。不会暴露请求字节，也不会重新求值规则。

`Observer: Send + Sync`，同一不可变规则集的多个事务共享一个注册实例。观察器自有的可变状态需自行同步。回调在处理线程同步执行。Rust 展开模式下回调 panic 会被捕获，不影响引擎结果（panic-abort 仍会终止进程）。

新增 `on_host_state(HostStateObservation)`，用于报告宿主提供的正文和响应状态。`Request` 中已有的值会在创建事务时同步报告；之后的附加或更新方法则在事务提交后触发回调。事件包含既有进程内事务 ID 和事务内递增序号；状态仅报告状态码，正文仅报告是否存在及字节长度，绝不包含正文内容。因此，没有正文输入不会产生事件，而 `Some(&[])` 会报告正文存在且长度为零。被拒绝的调用和接受但值未改变的状态更新不会产生事件。正文提交成功但返回干预状态时仍会报告，因为宿主正文已提交。该方法有默认空实现，旧 `Observer` 无需修改。可执行测试：`cargo test --locked -p modsec --test extension_regressions host_state_observer::`。

`on_tx_assignment` 在普通字面量 `setvar:TX.name=value` 成功执行时，于动作执行点报告类型化的 `TxAssignment`：进程内事务令牌、阶段、可选规则 ID、规范化小写 TX 名称及赋值字节。名称和字节切片仅在回调期间借用；如需保留，请由调用方复制。回调顺序遵循动作执行顺序。展开模式下回调 panic 会被吞掉，求值继续。

此首版回调有意限定范围：不报告宏值赋值、算术 setvar、删除、正则选择赋值、链规则、非 TX 集合或其他 API 的变更；不提供旧值，也不报告失败尝试。它仅针对事务本地状态，并非审计日志。

`on_message(MessageObservation)` 仅在 `RuleMessage` 已追加到事务保留的 `messages()` 列表后报告。回调只读借用该精确记录，不格式化或写入外部日志。`transaction_id` 和阶段标识事务及求值阶段；`occurrence` 是该事务完整消息列表中的从零开始索引，因此重复文本及不同阶段的记录仍可区分。`nolog`、未匹配规则及未保留的消息不会回调。消息回调在对应规则结果回调之后（包括拒绝规则），阶段完成回调之前。发布前发生求值错误时不会回调该记录；已发布前缀仍保留并已观察。重复阶段调用不会重复发布。并发事务之间不保证全局顺序。

`on_log_delivery(LogDeliveryObservation)` 报告有效且非干预性 `log` 匹配所产生的宿主 warning 交付。它是单独的通知通道，但当前有限映射仅在 warning 有对应保留的 `RuleMessage` 时报告；仅有保留记录并不意味着 warning 已交付。回调同步且不返回错误；保留记录仅在调用期间借用，回调 panic 按现有 observer 约定处理。v3.0.17 `setServerLogCb` 实测区分 warning 交付、保留记录和干预：pass/log 交付一条 warning；deny/log 保留记录并产生一次 status-409 干预，但不调用 warning 回调；两个 pass/log 后接 deny/log 产生两条 warning 和一次干预。`nolog` 和新事务未匹配均无 warning。干预动作的日志与此回调分离。Rust 结构化事件不序列化回调文本，也不执行 I/O/任意 sink 分发。Redirect 路径不在范围内。

示例结果：

```text
RuleObservation { transaction_id: 42, phase: 1, rule: RuleEvent { rule_id: 7001, matched: false, intervention: None } } // 未匹配
RuleObservation { transaction_id: 42, phase: 2, rule: RuleEvent { rule_id: 7002, matched: true, intervention: Some(403) } } // 拒绝命中
```

借用的请求输入在事务生命周期内有效，无需 `'static`。运行示例：`cargo run -p modsec --example observer_phases`。

阶段边界可通过 `on_phase_context(PhaseObservation)` 获取，其中包含与规则观察相同的不透明 `transaction_id`。新增的 `Transaction::observer_transaction_id()` 访问器允许宿主在回调前读取该令牌。现有实现无需修改：默认上下文钩子恰好调用一次旧版 `on_phase`。需要直接获取关联信息时可重写上下文钩子。令牌仅用于进程内关联，不是外部标识、请求 ID 或持久 ID。可运行 `cargo test --locked -p modsec --test extension_regressions phase_observer_context::` 查看示例。

每次显式响应头、响应体和日志阶段调用均可通过 `on_phase_call` 获得有限且类型化的结果（包括重复调用及先前错误后的调用）。`PhaseCallObservation::phase` 直接标识公开入口（`ResponseHeaders`、`ResponseBody` 或 `Logging`），宿主无需从旧回调推断；旧回调的送达行为和次数保持不变。调用序号按阶段和事务分别计数，进程内事务令牌可区分交错事务。结果保留 `Result<Outcome, TransactionError>` 的类型分类，不复制错误文本或正文数据。该回调为可选启用。参见 `cargo test -p modsec --test extension_regressions phase_call_observer::`。

事件结果区分 `Continue`、各类干预决策及类型化失败类别，不携带诊断字符串。phase 3 拒绝后的重复调用仍返回既有的 `Continue`，并报告第二次完成，但不会重新执行规则。缺少响应头不一定构成错误。此观察器仅为 Rust 宿主功能，不宣称与原生回调等价。crate 级 rustdoc 提供交错 apple/pear 标签的可执行示例。

## 借用的消息字节

`Observer::on_message_with_metadata` 与 `Observer::on_log_delivery_with_metadata` 接收 `MessageByteMetadata` 视图，可通过 `message_bytes()`、`logdata_bytes()` 和有序的 `tag_bytes()` 访问。默认实现仅转发一次到现有回调，因此旧观察器保持源码兼容；旧观察结构体保留原字段。这些切片仅在同步回调期间借用事务保留的数据，不应在回调结束后保存。`Option` 用于区分缺失/不支持与存在但为空；标签顺序及重复项均保留，展示字符串不变。特殊拒绝或合成记录可能没有原始展开字节，此时有意返回 `None`。该扩展描述 Rust 引擎保留的普通数据，不声称扩展特定行为与原生实现等价。
