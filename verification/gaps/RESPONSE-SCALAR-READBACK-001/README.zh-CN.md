# RESPONSE-SCALAR-READBACK-001：响应标量投影与宿主回读

- 类别：宿主 API 投影 / 兼容性证据
- 状态：已有实现回归；原生 phase 3/4 配对证据待补
- 范围：普通精确选择器 `RESPONSE_STATUS`、`RESPONSE_PROTOCOL` 及独立的 `Transaction::readback` 宿主 API。不声称接受别名。
- 实现回归：`crates/modsec/tests/status_aliases.rs`，尤其是 `scalar_response_readback_is_phase_independent_and_preserves_bytes` 和 `host_status_revision_is_after_phase_three_and_visible_to_phase_four`。
- 命令：`cargo test --locked -p modsec --test status_aliases`。

Rust 回归检查十进制状态投影、原始非 UTF-8 协议借用、已提供空值与不可用的区别、不支持别名错误、phase-3 规则投影、受支持宿主更新后的 phase-4 可见性，以及 phase 4 后不可变。这些断言仅是 Rust 实现证据，不是独立兼容性对照。

所需独立配对测量须在未经修改的 ModSecurity v3.0.17 与本 Rust 实现中，对同一合成成功 2xx 响应和普通 pass/log 规则进行测试，分别记录 phase-3、phase-4 规则级观察及后续宿主回读。须如实描述原生公开 API，不能伪称具有等价 Rust 宿主 API。精确命令、源文件/输入/环境及双方原始输出附齐前，本记录保持开放。范围不包括计数、响应媒体行为、策略、干预或流量。
