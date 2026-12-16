# Bare target operand in SecRuleUpdateTargetById

Scope: ordinary `SecRuleUpdateTargetById` target parsing only. Action-update behavior, `SecAction` targets, and memory-include policy remain open; this record does not claim compatibility for them.

The five checked-in profile files are the exact physical inputs to both clients. They share the same rules: a real `REQUEST_METHOD` variable rule, an update targeting `REQUEST_URI`, and a following label rule. Native is invoked once per file (a fresh process and ruleset each time); Rust's test uses `Engine::load_file` on those same paths. Every accepted profile executes two fresh GET `/fruit` transactions and asserts labels 91501 (update has effect) and 91502 (following declaration was not swallowed). `crlf.conf`, `no-final-newline.conf`, `quoted.conf` and `missing.conf` are byte-level variants of `lf.conf` as their names describe; they are committed as physical fixtures so no hidden in-memory transformation occurs.

The ordinary public native client and Rust regression use the same physical fixture:

```sh
g++ -std=c++17 -O2 verification/bare-id-target/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/bare-native
for p in lf crlf no-final-newline quoted missing; do /tmp/bare-native "verification/bare-id-target/$p.conf"; done
cargo test -p modsec --test bare_id_target --locked
```

## Measurements (2026-12-16)

Baseline is pristine installed ModSecurity v3.0.17 (`/opt/modsecurity-3.0.17`; `pkg-config --modversion modsecurity` = `3.0.17`; public `engine.whoAmI()` = `ModSecurity v3.0.17 (Linux)`). Native client uses only the public `RulesSet::load`, `Transaction`, `processURI` and `processRequestHeaders` API; every profile invocation is a fresh process. Rust result command and client source are listed above. No instrumentation or external traffic is used.

| Profile / physical path | Native loader | Native two fresh-transaction observations | Rust test |
|---|---:|---|---|
| LF (`lf.conf`) | 2 | each: `messages=2 id=91501 id=91502` | accepted; each transaction sees both labels |
| CRLF (`crlf.conf`) | 2 | each: `messages=2 id=91501 id=91502` | accepted; each transaction sees both labels |
| No final newline (`no-final-newline.conf`) | 2 | each: `messages=2 id=91501 id=91502` | accepted; each transaction sees both labels |
| Quoted operand (`quoted.conf`) | 2 | each: `messages=2 id=91501 id=91502` | accepted; each transaction sees both labels |
| Missing operand (`missing.conf`) | -1 | rejected; native diagnostic reports line 3, column 116 and reaches following declaration text | rejected |

The bare `REQUEST_URI` update makes `/fruit` match rule 91501 for a GET request, although that rule's operator tests `REQUEST_METHOD`; this distinguishes a real effective update from mere parser acceptance. Rule 91502 tests the same request method and is intentionally the following declaration. Native emits benign no-log-callback notices. Before this change, Rust required the quoted operand. The generic grammar change is limited to supported ordinary ID-update targets; the native missing-operand diagnostic quirk is not reproduced. Other #787 limitations remain open.

## 中文记录

范围仅为普通 `SecRuleUpdateTargetById` 目标解析。动作更新语义、`SecAction` 目标和内存 include 策略仍未解决；本记录不声称覆盖 #787 的其他限制。

五个已提交的 profile 文件是两个客户端共用的实际物理输入。它们以字节变体形式保存（LF、CRLF、无末尾换行、带引号操作数、缺失操作数），而不是在任一客户端中转换。原生端对每个文件单独启动进程并加载文件；Rust 测试使用 `Engine::load_file` 加载相同路径。每个成功 profile 均执行两个全新 GET `/fruit` 事务，断言 91501（更新生效）及 91502（后续规则未被吞掉）。上方列出客户端源码与精确命令。

基准为未经修改的已安装 ModSecurity v3.0.17（`/opt/modsecurity-3.0.17`；`pkg-config --modversion modsecurity` 为 `3.0.17`；公开 `engine.whoAmI()` 返回 `ModSecurity v3.0.17 (Linux)`）。原生端使用公开 `RulesSet::loadFromUri`、`Transaction`、`processURI` 和 `processRequestHeaders` API；各文件均由独立进程直接加载。LF、CRLF、无末尾换行及带引号操作数均被接受，两个新事务都观察到标签 91501、91502；缺失操作数被拒绝。原生错误报告 line 3、column 116，诊断范围延伸到后续声明。Rust 对相同文件使用 `Engine::load_file`，执行相同行为断言。更新令 GET `/fruit` 命中 91501，后续声明 91502 正常执行；并非仅语法接受测试。原生无日志回调提示无害。修复前 Rust 要求带引号操作数。本次生成语法仅改普通 ID 更新支持目标；其他 #787 限制仍保持开放。
