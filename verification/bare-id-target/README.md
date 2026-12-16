# Bare target operand in SecRuleUpdateTargetById

Scope: ordinary `SecRuleUpdateTargetById` target parsing only. Action-update behavior, `SecAction` targets, and memory-include policy remain open; this record does not claim compatibility for them.

Fixture `lf.conf` uses a real `REQUEST_METHOD` variable rule, pass/log-only labels, then a distinct declaration. The bare `REQUEST_URI` target is intended to make `/fruit` observable on a `GET` transaction; the following rule detects accidental declaration swallowing. Each process constructs fresh transactions. The public native client is `native.cpp` and reads the same physical config path as the Rust client.

Build/run native against pristine installed v3.0.17:

```sh
g++ -std=c++17 -O2 verification/bare-id-target/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/bare-native
/tmp/bare-native verification/bare-id-target/lf.conf
```

Rust comparison: `cargo test -p modsec --test bare_id_target --locked`.

Measured baseline: pending execution. Record installed runtime version with `pkg-config --modversion modsecurity`; do not infer acceptance from documentation. Profiles to retain are LF, CRLF, no final newline, quoted operand, and missing operand. This fixture specifically tests ordinary rule target updates; it does not cover action-update semantics or unrelated #787 limitations.

## Measurements (2026-12-16)

Installed source/runtime: `/opt/modsecurity-3.0.17`, `/usr/local` `pkg-config` reports `3.0.17`; `engine.whoAmI()` reports `ModSecurity v3.0.17 (Linux)`. Client was compiled with `g++ -std=c++17 verification/bare-id-target/native.cpp $(pkg-config --cflags --libs modsecurity)`. Rust command is the test command above. The native client uses `RulesSet::load(bytes.c_str())` and `Transaction`/`processURI`/`processRequestHeaders` public API. Every native invocation was a fresh process; each ran two fresh GET `/fruit` transactions.

| Physical input profile | Native load | Native observations per transaction | Rust test |
|---|---:|---|---|
| LF (`lf.conf`) | 2 | labels 91501, 91502 | pass |
| CRLF | 2 | labels 91501, 91502 | pass (parser profile acceptance) |
| no final newline | 2 | labels 91501, 91502 | pass (parser profile acceptance) |
| quoted `REQUEST_URI` | 2 | labels 91501, 91502 | pass |
| missing operand | -1 | rejects; parser error at line 3, column 116, and its diagnostic consumes text from the following declaration | pass (rejected) |

Native temporary profile construction used byte-level LF-to-CRLF conversion and removed only the final LF; quoted profile replaced the target spelling; missing-operand profile removed the target token. For this control, v3.0.17's loader rejects but reports a diagnostic span that reaches the following statement. The Rust malformed-operand regression checks rejection; diagnostics stay owned by Rust's parser. Output includes benign native warning log callback notices; no traffic leaves the local process.

The before-change Rust grammar at parent `0b1bd45d` required quoted target syntax (the new implementation changes only its generated `SecRuleUpdateTargetById` operand production). The ordinary baseline above demonstrates v3.0.17 accepts the bare form and actually evaluates the modified target. This task intentionally does not resolve the native missing-operand diagnostic quirk or other #787 gaps.

## 中文记录

范围仅为普通 `SecRuleUpdateTargetById` 的裸目标操作数。动作更新语义、`SecAction` 目标及内存 include 策略仍未解决；不宣称覆盖 #787 的其他限制。

夹具 `lf.conf` 使用真实的 `REQUEST_METHOD` 请求变量规则、仅 pass/log 的标签，并在更新语句后放置独立规则。裸 `REQUEST_URI` 使 GET `/fruit` 命中规则 91501；后续声明 91502 用于检测解析器是否吞掉下一条规则。原生端每次调用均启动独立进程，并执行两个全新事务；Rust 回归也执行两个独立事务。

已安装 `/usr/local` 和 `/opt/modsecurity-3.0.17` 均为未经修改的 v3.0.17；`pkg-config --modversion modsecurity` 为 `3.0.17`，运行时 API 返回 `ModSecurity v3.0.17 (Linux)`。原生客户端以 README 中的命令编译，使用公开 `RulesSet::load`、`Transaction`、`processURI` 和 `processRequestHeaders` API。LF、CRLF、无末尾换行和带引号形式均加载成功，每个新事务均观察到 91501、91502；Rust 对应配置测试通过。缺操作数配置被原生拒绝（line 3, column 116），但错误文本延伸到后续声明；Rust 回归确认缺操作数被拒绝。输出中的原生 warning 是未配置日志回调提示，行为只涉及本机合成事务。

提交前 Rust 父版本 `0b1bd45d` 的生成语法要求目标带引号；本次只调整普通 ID 更新语句的生成语法。其余 #787 限制保持开放。
