# Bare target operand in SecRuleUpdateTargetById

Scope: ordinary `SecRuleUpdateTargetById` target parsing only. Action-update behavior, `SecAction` targets, and memory-include policy remain open; this record does not claim compatibility for them.

`lf.conf` is the single byte source for all profiles. Both clients deterministically derive profiles from its bytes: `lf` unchanged, `crlf` inserts CR before each LF, `no-final-newline` removes the final LF only, `quoted` wraps the target token in quotes, and `missing` removes only the operand. Native loads each profile in its own fresh process. For every accepted profile both clients load the real `REQUEST_METHOD` variable rule, execute two fresh GET `/fruit` transactions and check labels 91501 (the updated target has an effect) and 91502 (the following rule was not swallowed).

The ordinary public native client and Rust regression use the same physical fixture:

```sh
g++ -std=c++17 -O2 verification/bare-id-target/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/bare-native
for p in lf crlf no-final-newline quoted missing; do /tmp/bare-native verification/bare-id-target/lf.conf "$p"; done
cargo test -p modsec --test bare_id_target --locked
```

## Measurements (2026-12-16)

Baseline is pristine installed ModSecurity v3.0.17 (`/opt/modsecurity-3.0.17`; `pkg-config --modversion modsecurity` = `3.0.17`; public `engine.whoAmI()` = `ModSecurity v3.0.17 (Linux)`). Native client uses only the public `RulesSet::load`, `Transaction`, `processURI` and `processRequestHeaders` API; every profile invocation is a fresh process. Rust result command and client source are listed above. No instrumentation or external traffic is used.

| Profile | Native loader | Native two fresh-transaction observations | Rust test |
|---|---:|---|---|
| LF | 2 | each: labels 91501, 91502 | accepted; each transaction sees both labels |
| CRLF | 2 | each: labels 91501, 91502 | accepted; each transaction sees both labels |
| No final newline | 2 | each: labels 91501, 91502 | accepted; each transaction sees both labels |
| Quoted operand | 2 | each: labels 91501, 91502 | accepted; each transaction sees both labels |
| Missing operand | -1 | rejected; native diagnostic reports line 3, column 116 and reaches following declaration text | rejected |

The bare `REQUEST_URI` update makes `/fruit` match rule 91501 for a GET request, although that rule's operator tests `REQUEST_METHOD`; this distinguishes a real effective update from mere parser acceptance. Rule 91502 tests the same request method and is intentionally the following declaration. Native emits benign no-log-callback notices. Before this change, Rust required the quoted operand. The generic grammar change is limited to supported ordinary ID-update targets; the native missing-operand diagnostic quirk is not reproduced. Other #787 limitations remain open.

## 中文记录

范围仅为普通 `SecRuleUpdateTargetById` 目标解析。动作更新语义、`SecAction` 目标和内存 include 策略仍未解决；本记录不声称覆盖 #787 的其他限制。

所有配置均从同一物理文件 `lf.conf` 的字节确定性生成：`lf` 原样，`crlf` 在每个 LF 前插入 CR，`no-final-newline` 仅移除末尾 LF，`quoted` 为目标加引号，`missing` 仅移除操作数。原生客户端每个 profile 独立启动新进程。两个客户端对每个成功加载的 profile 均创建两个全新 GET `/fruit` 事务，并检查 91501（目标更新确实生效）和 91502（后续规则未被吞掉）。上方提供原生与 Rust 客户端源码、实际命令。

基准为未经修改的已安装 ModSecurity v3.0.17（`/opt/modsecurity-3.0.17`；`pkg-config --modversion modsecurity` 为 `3.0.17`；公开 `engine.whoAmI()` 返回 `ModSecurity v3.0.17 (Linux)`）。原生端仅使用公开 `RulesSet::load`、`Transaction`、`processURI` 和 `processRequestHeaders` API；各 profile 均独立进程，无插桩或外部流量。LF、CRLF、无末尾换行及带引号操作数均被接受，两个新事务都观察到 91501、91502；缺失操作数被拒绝。原生错误报告 line 3、column 116，诊断范围延伸到后续声明。Rust 对相同物理夹具做确定性字节 profile 转换，并执行相同有效行为断言。目标更新使 GET `/fruit` 命中 91501，且后续声明 91502 正常执行；因此不只是语法接受测试。原生无日志回调提示为无害提示。修复前 Rust 要求带引号操作数。本次生成语法仅改普通 ID 更新支持目标；其他 #787 限制仍保持开放。
