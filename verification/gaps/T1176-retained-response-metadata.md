# T-1176 retained response metadata / T-1176 保留的响应元数据

Status: author paired reproduction completed; independent confirmation pending. Scope is synthetic phase-3 `pass,log` metadata only; no traffic actions or security-policy behavior.

## Evidence / 证据

The native archive is `verification/gaps/T1176-native/` (original artifact SHA-256 `ec19ea068d6e59676ae6810c4b475a4ff0f8d13822acc8d6e90e4f996e0441df`). It retains exact physical configs, unmodified v3.0.17 runner/source, environment, and raw stdout/stderr. Native `bash verification/gaps/T1176-native/reproduce-separate.sh` ran each metadata action separately. For apple/pear attachments it retained `fruit=apple` / `fruit=pear` (tag `fruit-apple` / `fruit-pear`); literal POST remained literal; matching PUT without the member yielded an empty suffix; PATCH nonmatch retained no record.

The permanent Rust regression `retained_metadata_interpolates_attached_response_header_member` in `crates/modsec/tests/rule_messages.rs` now loads the exact physical `msg.conf`, `logdata.conf`, and `tag.conf` using `Engine::load_file`. It uses `/other`, phase 3, one synthetic response header, apple/pear fresh transactions, literal, absent matching member, and nonmatch. Rust borrows response headers on request construction, unlike native `addResponseHeader` immediately before `processResponseHeaders`; both make the field available at the response phase boundary. The separately asserted `msg`, `logdata`, and `tag` observations match the native evidence.

Rust commands: `cargo test -p modsec --test rule_messages --locked retained_metadata_interpolates_attached_response_header_member -- --exact` (1 passed at ff09108) and `cargo test -p modsec --test rule_messages --locked` (70 passed). The author reran `bash verification/gaps/T1176-native/reproduce-separate.sh` on 2026-12-15 (exit 0); it rebuilt and executed three separate configs against unmodified installed v3.0.17. Raw output and reproduction commands are retained under `T1176-native/`, checksummed in `SHA256SUMS`; the Rust test asserts rather than emits a transcript. This is author paired evidence, not independent §5.5 verification. ASCII `X-Fruit` only; no claim for arbitrary variables, non-UTF-8 values, or other lifetime paths.

## 中文

状态：作者已完成配对复现，等待独立确认。范围仅为合成事务 phase 3 的 `pass,log` 元数据；不涉及流量动作或安全策略。原版 v3.0.17 的物理规则、运行器源码、环境及 raw stdout/stderr 保存在 `verification/gaps/T1176-native/`。Rust 永久回归通过 `Engine::load_file` 读取完全相同的三个物理配置，逐独立检查 msg、logdata、tag：apple/pear 新值、字面量、匹配但缺失成员的空后缀、非匹配无记录，均与原版结果一致。作者于 2026-12-15 再次运行 `bash verification/gaps/T1176-native/reproduce-separate.sh`，退出码 0，分别重建并执行三份配置。原版在响应阶段前调用 `addResponseHeader`；Rust 在请求构造时借用响应头，并于 phase 3 前处理，两端均在该阶段可见。专项测试 1 项通过，完整 `rule_messages` 测试目标 70 项通过。命令和原始输出见上方及本目录。此结果为作者证据，非独立 §5.5 复验；仅覆盖 ASCII 合成字段，不外推至其他变量或非 UTF-8 值。
