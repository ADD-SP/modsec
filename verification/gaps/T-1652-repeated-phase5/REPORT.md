# T-1652 — repeated phase-five evaluation and finalization

Status: measured semantic difference; no opt-in replay API in this change. Category: semantic difference. Rust baseline: `75a8e1e6d22da64bcfe926b8b135505ea3266735`.

## Design decision and evidence

Phase five currently finalizes a transaction: it evaluates phase-five rules at most once, and records audit eligibility from the resulting messages/status. An ordinary repeat evaluation is not equivalent to reopening that phase. Rule evaluation can mutate TX and other collections, emit rule messages/observer events, run arbitrary registered actions, and affect final audit selection. Replaying after finalization cannot safely distinguish ordinary rule effects from duplicate final notifications, audit/sink writes, resource commits, or terminal actions. Resetting the phase guard would reopen a finalized transaction and violate the required observer/finalization invariants. Therefore this increment preserves the measured difference rather than adding a misleading no-op or unsafe replay API. A future opt-in would require an engine-level contract separating repeatable rule evaluation from one-time finalization and explicitly specifying effects/actions; alternatively callers can create a fresh transaction for each independent request, or use a separate non-finalizing explicit rule-evaluation API if such semantics are designed and validated.

Native source `native.cpp` uses the v3.0.17 public C++ API, shared physical in-memory rules and fresh transactions, and calls `processLogging` three times per transaction. Rule: phase 5, `REQUEST_METHOD @streq GET`, `pass,log`, fixed local synthetic label `fruit`, and `setvar:TX.counter=+1`. Native returned success (`1`) each time and the message count progressed 1, 2, 3 for each fresh transaction. This demonstrates actual repeated ordinary evaluation, not merely repeated return values. There is no configured audit/debug sink, persistence, intervention or external traffic. The Rust client `rust.rs` uses the public Rust API and identical rule text. It observes one message and TX counter `1` after the first call, and still one / `1` after the second. A miss stays empty on both calls. Thus current Rust's repeated call is idempotent after finalization, unlike native ordinary phase-five rule evaluation.

## Reproduction

Environment: installed public ModSecurity `pkg-config --modversion modsecurity` = `3.0.17`; engine source supplied at `/opt/modsecurity-3.0.17`; Rust workspace locked dependencies. No custom audit/debug sink or persistence is configured. Native build/run:

```sh
g++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1652-native
/tmp/t1652-native
```

Rust:

```sh
cargo test --locked -p modsec --test repeated_logging
```

`native.raw` contains the captured native stdout/stderr. Native's default server logger emits its normal warning on each `log` action because no callback is installed; this is the engine's default behavior, not an explicitly configured sink. The report compares public return values and rule-message count; the Rust regression additionally verifies public TX counter values. The native probe intentionally avoids private TX-collection internals. It exercises matched repeated calls and three fresh transactions, not no-match native behavior, concurrent calls, sink or persistence interactions, or terminal action combinations. No assertion is made about those unmeasured cases.

## 中文

状态：已测得语义差异；本次不提供 opt-in 重放 API。类别：语义差异。Rust 基线：`75a8e1e6d22da64bcfe926b8b135505ea3266735`。

阶段五当前会完成事务最终化：最多求值一次，并根据消息/状态记录审计资格。普通重复求值并不等价于重新打开该阶段。规则可修改 TX 等集合、产生消息和观察者事件、运行任意注册动作，并改变最终审计选择。最终化后重放无法安全地区分普通规则效果与重复的最终通知、审计/日志 sink 写入、资源提交或终止动作。因此本增量保留实测差异，不增加误导性的空操作或不安全重放 API。未来 opt-in 需要引擎级契约，将可重复规则求值与一次性最终化分离，并明确动作效果；替代方案是每个独立请求创建新事务，或另行设计并验证非最终化的显式规则求值 API。

`native.cpp` 使用 v3.0.17 公共 C++ API、共享内存规则和新事务，每事务调用三次 `processLogging`。规则匹配 GET，phase 5，`pass,log`，合成标签 `fruit`，并执行 `setvar:TX.counter=+1`。原生每次返回成功 `1`，消息数按 1、2、3 增加；三个事务分别如此。这证明真实重复求值。无配置审计/调试 sink、持久化、干预或外部流量。Rust 客户端 `rust.rs` 使用相同规则文本。Rust 首次调用后为一条消息、计数 `1`，第二次仍为一条及 `1`；未匹配规则两次均无消息。故当前 Rust 重复调用在最终化后幂等，与原生普通 phase-five 求值不同。

环境、命令及局限见上文。`native.raw` 保存原生 stdout/stderr；未安装回调时原生日志动作会触发默认 server logger 警告，并非显式配置 sink。对照原生公开返回值和消息数，Rust 回归另检查公开 TX 计数。原生探针不读取私有 TX 集合。尚未覆盖原生 miss、并发、sink/持久化交互或终止动作，不推断这些范围的行为。
