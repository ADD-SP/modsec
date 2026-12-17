# 普通参数名称候选项观测

本证据仅涵盖普通、非链式、非 `multiMatch` 的 `ARGS_NAMES`、`ARGS_GET_NAMES` 和 `ARGS_POST_NAMES` 选择器。不涵盖斜杠选择器、模式、规则链、`multiMatch`、审计记录或 ModSecurity 总体兼容性。

源码 BEFORE 包及公开夹具保存在 `evidence/before/`；其中包含公开评论全文。源码归档 SHA-256 为 `e07e333ef1b2c23635b8aecd596f0d6272bfb539ae6d10a94630b7c601776c9c`。参与设计者针对生产检查点 `6b14a9be0b692e12662a5f2ff27c51687d9ea1f4` 的 AFTER 包保存在 `evidence/after-bare/`，归档 SHA-256 为 `86a54218a28cba0cecc953157f3fcb182be3680d4f6c2b4c7d4a886d9e139e8a`。该测量早于后续字面身份变更，仅可证明 bare 重复效果修复。原始输出、规范化结果、客户端、相同物理规则/输入文件、命令、版本和端点来源均予保留。这些是作者及参与设计者的测量，不是独立审查。

公开的精确 `duplicate.conf` 已在 `crates/modsec/tests/request_fields.rs` 中设永久回归：五个成功匹配的查询/表单物理候选会产生五次增量，可由阶段 3 规则 229102 观察；阶段 2 仍仅保留一条消息 229101，内容为 `ARGS_NAMES:PeAcH=peach`。新鲜的仅值负例保留零计数且无消息。根因为通用动作调度器原先未将这些普通名称集合纳入现有候选重放谓词。修复按成功候选调度普通 TX setvar，同时保持规则消息只记录一次。

字面选择器夹具由另一项永久回归单独覆盖。测试断言原始物理拼写 `ARGS_NAMES:PEACH`、精确首条消息/日志数据、两次 TX 效果及查询顺序下的阶段 3 规则 229111，而非选择器文字本身。同一测试反转两个查询项，并断言精确的 `ARGS_NAMES:Peach` TX 身份及阶段 3 见证规则 229113；还包含一个无 TX 写入且无消息的新鲜负例。这些原生回归测试本身不能证明配对兼容性。最终检查点的字面行为尚无配对原生 AFTER 证据，因此此处不宣称字面兼容。更广泛 GET/POST/混合标签矩阵也尚未验证。

验证：`cargo test --workspace --locked` 在 `841dfa4f4fc3eca98c52da7961f63ed327d7e573` 通过；同一生产内容的 `cargo clippy --workspace --all-targets --locked -- -D warnings` 通过。`cargo +nightly fmt --all -- --check` 首次发现新增代码格式问题，修复后在 `5839b160899a7c29a755c6217c89c54faef9054e` 通过。`request_fields` 二进制在该 SHA 下 100 项测试全部通过。工作区测试包含既有 §2.1 phase1 测试；可直接运行 `cargo test -p modsec --test phase1 --locked`。

未新增或修改 FFI/unsafe 代码；无项目自写 unsafe 对象受影响。未新增依赖。原生对照仅为参与设计者的源码配对运行，非独立证据。不涉及官方套件、流量、真实策略或安全场景。
