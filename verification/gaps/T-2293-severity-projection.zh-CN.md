# T-2293 — 普通严重级别元数据投影

状态：已增加回归覆盖；并行对照任务的公开接口配对证据尚待完成。本记录不构成兼容性结论。

## 范围与复现

持久化 Rust 回归位于 `crates/modsec/tests/compiled_metadata_native_fixtures.rs`（测试 `ordinary_severity_labels_are_retained_and_projected_from_secaction_and_secrule` 与 `phase_default_severity_labels_numeric_values_and_rule_override_are_retained`）。运行：

```sh
cargo test -p modsec --test compiled_metadata_native_fixtures
```

测试覆盖八种规范普通严重级别标签、大小写变体、0–7 数值、规则显式覆盖、阶段默认严重级别继承、所选公开 `RuleLabel` 读取结果，以及合成的本地 pass/log 规则保留的消息严重级别。Rust 对负数、小数和非数字严重级别报告加载错误。测试尚未证明原生实现对这些输入的接受/拒绝或消息顺序/关联数据一致；须等待配对报告。

未修改生产 lowering：当前 Rust 路径测试通过。未测试独立审计输出或目的地。这些值属于普通规则元数据，不代表宿主效果。
