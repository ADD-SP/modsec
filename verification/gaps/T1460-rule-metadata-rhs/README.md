# T-1460 current RULE metadata in setvar RHS

## Scope and result

The ordinary rule assignment RHS now expands `%{RULE:msg}` and `%{RULE:logdata}` using the effective metadata of the rule currently executing. The values are expanded when each assignment runs, before insertion, with the then-current TX values. This does not change direct RULE selectors, ID/revision compatibility, destination expansion, or logging sinks. Native v3.0.17 and Rust agree on the discriminating assignments below. The C++ harness observes only the later rule outcome; Rust additionally asserts exact TX byte readback and a later log rule. `nolog` prevents the assignment rule's own message from being used as evidence.

## Reproduction

Physical shared input: `rules.conf`. Native baseline: installed unmodified ModSecurity `3.0.17` (`pkg-config --modversion modsecurity`); official sources at `/opt/modsecurity-3.0.17`, no instrumentation. C++17 client: `probe.cpp` (public API, synthetic local request only).

```sh
pkg-config --modversion modsecurity
c++ -std=c++17 verification/gaps/T1460-rule-metadata-rhs/probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1460-native
/tmp/t1460-native "$PWD/verification/gaps/T1460-rule-metadata-rhs/rules.conf"
# load=5 error=
# phase=1 intervention=1 status=452
cargo test -p modsec --locked --test setvar_destination_macro
```

Both clients consume the exact same physical `rules.conf`: the C++17 public-API client reads its path argument and the Rust integration test uses `include_str!` on that file. It sets `TX.kind=apple`, defines substantive message `fruit=%{TX.kind}` and logdata `picked=%{TX.kind}`, copies both current-rule macros into distinct TX keys, then mutates `TX.kind=changed`. Later rules check both copied values, and two later log rules emit readback data before a final matching deny. Rust asserts exact TX byte values, both later log records and the final rule ID/status. Native's final status 452 proves the later selectors matched; its two warning records also show log-rule execution. No inference is drawn from absent messages.

## Cases and limitations

- Positive: msg and logdata copied into separate destinations before subsequent TX mutation; later rules read each value.
- Source TX value written before RHS; subsequent mutation proves RHS was evaluated at assignment time.
- Missing metadata: matched `nolog` rule without msg/logdata writes `|`.
- No-match rule does not assign; fresh transaction begins without the key and then assigns on its own match.
- Literal assignment and existing missing TX RHS cases remain covered in the named Rust target.
- No cycle/self-reference, security, logging-sink, or traffic probes. Native readback is via public rule predicates, not private state inspection.

Commands were run in the project workspace on Rust checkout `713f15328667f426ed64dd48687462ba12f93f4b` (implementation parent `3a38ed08f2168392d36cde2144bfe6cb06cb30ef`); native package reports 3.0.17. Native output: `load=5 error=` and `phase=1 intervention=1 status=452`. Rust targeted test target: 6 passed. Library unit target: 254 passed on default installed Rust toolchain. Stable toolchain was unavailable (`cargo +stable ...`: toolchain not installed); Clippy and workspace run remain outstanding. Nightly fmt check passed after applying formatting.

### 中文

普通规则赋值 RHS 现在会使用当前执行规则的有效元数据展开 `%{RULE:msg}` 与 `%{RULE:logdata}`。展开发生在每次赋值执行时、写入之前，并读取当时的 TX 值。此改动不改变直接 RULE 选择器、ID/revision 兼容性、目标展开或日志接收端。未修改的 v3.0.17 与 Rust 在以下区分用例上结果一致。C++ 客户端仅通过后续规则结果观察；Rust 还断言精确 TX 字节读回及后续日志规则。赋值规则使用 `nolog`，不以自身消息是否出现作为证据。

复现命令、物理共享输入 `rules.conf`、C++17 公共 API 客户端 `probe.cpp` 及输出见上文。原生环境为本地安装的未修改 ModSecurity 3.0.17（`pkg-config --modversion modsecurity`），源码目录 `/opt/modsecurity-3.0.17`，未插桩，仅合成本地请求。相同 `rules.conf` 由原生客户端加载；Rust 公共 API 回归位于 `crates/modsec/tests/setvar_destination_macro.rs`。规则先设置 `TX.kind=apple`，再将含 `%{TX.kind}` 的实质 msg/logdata 分别复制到不同 TX 键，随后改写 TX.kind。后续谓词检查两项复制值，另一个后续日志规则检查读回。两个客户端使用同一物理 `rules.conf`：C++17 公共 API 客户端读取传入路径，Rust 集成测试通过 `include_str!` 读取同一文件。规则设置 TX.kind=apple，定义 substantive msg/logdata，分别复制到两个 TX 键，再修改 TX.kind；后续规则检查复制结果，并在最终 deny 之前执行两个日志读回规则。Rust 断言 TX 字节值、两条后续日志记录及最终规则 ID/状态。原生状态码 452 证明后续选择器命中，且两条 warning 记录也显示日志规则确实执行；不根据消息缺失推断结果。

覆盖：命中规则、赋值 RHS 前设置源 TX、RHS 后修改源 TX、无元数据的 nolog、未命中控制、全新事务控制、字面赋值及已有缺失 TX RHS 用例。未测试循环/自引用、安全场景、日志接收端或流量。原生读回通过公开规则谓词，不访问私有状态。
