# T-2293 — 普通严重级别元数据投影

状态：配对作者探测报告发现并修复了一项限定范围的 lowering 差异；基于源码的证据包待提交，独立审查尚未完成。

## 范围与复现

持久化 Rust 回归位于 `crates/modsec/tests/compiled_metadata_native_fixtures.rs`（测试 `ordinary_severity_labels_are_retained_and_projected_from_secaction_and_secrule` 与 `phase_default_severity_labels_numeric_values_and_rule_override_are_retained`）。运行：

```sh
cargo test -p modsec --test compiled_metadata_native_fixtures
```

测试覆盖八种规范普通严重级别标签、大小写变体、0–7 数值、规则显式覆盖、阶段默认严重级别继承、所选公开 `RuleLabel` 读取结果，以及合成的本地 pass/log 规则保留的消息严重级别。SecRule 和 SecAction 对负数、小数和非数字严重级别均报告加载错误；数值 8 仍被接受。配对探测报告指出此前 Rust 的 SecRule/SecAction lowering 接受 -1，而 v3.0.17 拒绝；共同解析器现已在三个 lowering 路径中拒绝负数值。另报告省略严重级别时公开 native 读取值为 0、Rust 为 None；此项独立投影差异未在此修改，待依据源码报告评估。本回归不断言有序消息及关联数据。

未修改生产 lowering：当前 Rust 路径测试通过。未测试独立审计输出或目的地。这些值属于普通规则元数据，不代表宿主效果。
