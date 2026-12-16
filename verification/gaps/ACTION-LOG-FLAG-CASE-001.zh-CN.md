# ACTION-LOG-FLAG-CASE-001

- 类别/状态：兼容性差异；Rust 实现已修正，限定范围的原版复验进行中。
- 范围：`SecRule`、`SecAction`、`SecDefaultAction` 与 `SecRuleUpdateActionById` 中普通 `log`、`nolog` 动作名的 ASCII 大小写变体。参数及其他动作名不折叠大小写；动作顺序仍按源码顺序处理。
- 发现依据：PR #908 的集成公开审查 #6372017410，在 v3.0.17 原版测得裸 `Log`/`NOLOG` 被接受，而两个 Rust 版本均拒绝。原版 `Log,msg:` 保留 `case lychee`，`NOLOG,msg:` 不保留消息。本记录不超出该证据和当前回归测试作泛化结论。
- 修复：仅在动作语义识别中对 `log`/`nolog` 使用 ASCII 不区分大小写比较，涵盖默认动作降低和普通规则/动作编译。更新动作原已有相应大小写处理。未知动作及非空 flag 参数仍拒绝。
- 永久回归：`crates/modsec/tests/log_flag_arguments.rs`、`crates/modsec/tests/log_flag_case.rs` 覆盖混合大小写、消息大小写保留、顺序、默认动作、SecAction、未知名称及参数拒绝。
- 验证：`cargo test -p modsec --test log_flag_arguments --locked`（3 项通过）；`cargo test -p modsec --test log_flag_case --locked`（2 项通过）；`cargo test -p modsec --lib --locked`（269 项通过）；更新原有预期后 `cargo test --workspace --locked` 通过；`cargo clippy --workspace --all-targets --locked -- -D warnings` 通过；`cargo +nightly fmt --all -- --check` 通过。
- 限制：指定路径及保留回调/读取行为的完整原版同夹具捕获正在另行整理。尤其不得从普通动作顺序推断更新动作语义。不声称广泛动作兼容性或 Gap 已关闭。

See [English record](ACTION-LOG-FLAG-CASE-001.md).
