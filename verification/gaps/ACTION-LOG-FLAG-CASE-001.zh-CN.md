# ACTION-LOG-FLAG-CASE-001

- 类别/状态：限定范围内的兼容性差异已在 Rust 修正；原版证据已随记录提交。证据仅适用于所列夹具。
- 范围：`SecRule`、`SecAction`、`SecDefaultAction` 与 `SecRuleUpdateActionById` 中普通 `log`、`nolog` 动作名的 ASCII 大小写变体。参数及其他动作名不折叠大小写；动作顺序仍按源码顺序处理。
- 发现依据：PR #908 的集成公开审查 #6372017410，在 v3.0.17 原版测得裸 `Log`/`NOLOG` 被接受，而两个 Rust 版本均拒绝。原版 `Log,msg:` 保留 `case lychee`，`NOLOG,msg:` 不保留消息。本记录不超出该证据和当前回归测试作泛化结论。
- 修复：仅在动作语义识别中对 `log`/`nolog` 使用 ASCII 不区分大小写比较，涵盖默认动作降低和普通规则/动作编译。更新动作原已有相应大小写处理。未知动作及非空 flag 参数仍拒绝。
- 永久回归：`crates/modsec/tests/log_flag_arguments.rs`、`crates/modsec/tests/log_flag_case.rs` 覆盖混合大小写、消息大小写保留、顺序、默认动作、SecAction、未知名称及参数拒绝。
- 验证：`cargo test -p modsec --test log_flag_arguments --locked`（3 项通过）；`cargo test -p modsec --test log_flag_case --locked`（2 项通过）；`cargo test -p modsec --lib --locked`（269 项通过）；更新原有预期后 `cargo test --workspace --locked` 通过；`cargo clippy --workspace --all-targets --locked -- -D warnings` 通过；`cargo +nightly fmt --all -- --check` 通过。
- 原版证据包：`verification/gaps/ACTION-LOG-FLAG-CASE-001/native-capture.tar.gz`（SHA-256 `6cb9b9ba648a14dbfd38cf890f33123ff2a68bbacf1087da627e5775ad9b37cf`）包含原版客户端源码、生成夹具、原始 JSONL、元数据、命令和汇总。测得的 `SecRuleUpdateActionById ... "nolog"` 案例仍保留原有日志标签；它不能证明 `msg` 替换行为。因此永久更新回归只检查不区分 ASCII 大小写的 `nolog` 接受，不再混入元数据更新。普通原版配对夹具覆盖有序回调/读取及 PUT/PATCH/PUT 命中/未命中；Rust 客户端源码为仓库内回归测试。
- 限制：捕获范围有限，不证明广泛动作兼容性，也不关闭无关差异；不对任意更新动作组合作完整行为结论。

See [English record](ACTION-LOG-FLAG-CASE-001.md).
