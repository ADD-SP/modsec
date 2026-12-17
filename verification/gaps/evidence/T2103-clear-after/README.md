# T-2103 paired RESOURCE clear measurement (AFTER)

## English

Participating-author measurement on exact Rust source checkpoint `511c1a53225de9843a3626f69b692b2209887280`, compiled from source; this is not an independent review or a blanket compatibility closure. Installed native reference is unchanged public ModSecurity v3.0.17 (version and release digest in `versions.txt`). Both clients consume the exact same physical `inputs/*.conf` files (and their same Include files) in fresh processes. Inputs are finite synthetic ordinary orchard/fruit labels; all actions are pass/log. No traffic, real policies, security scenarios, instrumentation, or intervention calls.

The two inputs specifically exercise the public clear example in #1018 comment #7792159915 in both its no-count and member-count forms. They delete a previously assigned literal `RESOURCE:label`, then observe direct value, count, retained logdata and later phases. Rust and native stdout message streams (`MSG` lines, in order) are identical on both fixtures; phase return representations differ (`1` native is `Ok(Continue)` Rust). Missing label is visible as empty retained readback, and count-zero witnesses execute. Two fresh-process repetitions per client and fixture had byte-identical stdout. Native stderr is retained but not compared verbatim (engine timestamps/format); Rust stderr is empty. No audit log was configured.

The archive `../T2073-paired-source-evidence.tar.gz` is the paired BEFORE record: it contains the exact input/source records and raw observations for old task base `9ae61fb1b3fb7a57d2228d6de3eacae555402233` and then-published #1018 head `6c5ac1aa8880e4ff69b1c7c9c5e90dc51150537e`; both show native clear success and Rust clear failure, including no-count control. Its source trees and reproduced public #1007 ancillary example are explicitly labeled as historical/reconstructed. The participating designer's subsequent note claimed a failing AFTER observation while naming a different SHA than this artifact's head; that conflicts with this exact-checkpoint source build and regression. This directory therefore supplies independently rerunnable AFTER raw evidence on the committed implementation. Do not infer native semantics outside these tested literal-bound controls, nor claim malformed selector syntax, expiry timing, full audit/error-log equality, or complete RESOURCE compatibility.

### Reproduction commands

From a clean repository checkout at the Rust SHA above, with the installed v3.0.17 reference and tool versions recorded above:

1. Place `sources/paired-rust.rs` temporarily at `crates/modsec/examples/t2103-paired.rs`.
2. Set `CARGO_TARGET_DIR=/tmp/t2103-target RUSTFLAGS='-D warnings'` and run `cargo build --locked -p modsec --example t2103-paired`; remove the temporary example after building.
3. Compile native source with `g++ -std=c++17 sources/paired-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2103-native`.
4. Copy `inputs/` to `/tmp/paired/evidence/fixtures/` (the checked-in Includes use this fixed path). Run each executable with the identical absolute `clear-direct.conf` and `clear-count.conf` path, redirecting stdout and stderr separately. Run each a second time in a fresh process.
5. Compare ordered stdout `MSG` streams. Compare semantic return values by mapping native process result `1` to Rust `Ok(Continue)`; do not normalize the underlying message order or data.

`versions.txt`, source checksums, fixture checksums, exact compiler command lines, and raw ordered outputs are preserved alongside this report. No executable artifacts are included.

## 中文

这是参与实现者在精确 Rust 检查点 `511c1a53225de9843a3626f69b692b2209887280` 上从源码构建的配对测量；不是独立审查，也不代表全面兼容性关闭。原生参照为未修改的公开 ModSecurity v3.0.17（版本和发布包摘要见 `versions.txt`）。两个客户端在新进程中读取完全相同的物理 `inputs/*.conf` 文件及其 Include 文件。输入仅为有限、合成的普通果园/水果标签，所有动作均为 pass/log；没有流量、真实策略、安全场景、插桩或干预调用。

这两个输入分别覆盖公开 #1018 评论 #7792159915 中的无计数和成员计数清除案例：先写入字面 `RESOURCE:label`，再清除，并观察直接值、成员计数、保留的 logdata 和后续阶段。两边 stdout 中有序 `MSG` 消息完全一致；阶段返回值表示方式不同（原生 `1` 对应 Rust `Ok(Continue)`）。缺失成员的 logdata 为空，计数为零的见证规则确实执行。每个客户端、每个夹具均在两个新进程中重复，stdout 字节完全一致。保留原生 stderr，但不逐字比较（引擎时间戳/格式可能变化）；Rust stderr 为空。未配置审计日志。

归档 `../T2073-paired-source-evidence.tar.gz` 是配对 BEFORE 记录：其中含旧 task base `9ae61fb1b3fb7a57d2228d6de3eacae555402233` 和当时已发布 #1018 head `6c5ac1aa8880e4ff69b1c7c9c5e90dc51150537e` 的精确输入/源记录及原始观测；两者均显示原生清除成功而 Rust 清除失败，包括无计数对照。其源码树和重建的公开 #1007 辅助示例均明确标记为历史记录/重建。参与测量的设计人员后来报告称 AFTER 仍失败，但所称 SHA 与该归档 head 不一致；这一说法与本目录对精确检查点的源码构建和回归测试冲突。本目录因此提供针对已提交实现、可独立复跑的 AFTER 原始证据。不得将这些观测外推到未测的 RESOURCE 行为，也不得声称畸形选择器、过期时间、完整审计/错误日志相等或 RESOURCE 全面兼容。

复现时按英文部分所列步骤，将 Rust 客户端临时置于 crate examples、使用锁定依赖及 `-D warnings` 构建，按 C++17 和本地 pkg-config 参数编译原生客户端，再以相同绝对配置路径分别运行并保存 stdout/stderr。版本、源码和夹具校验和、命令行及原始有序输出均随报告保存；不含可执行文件。
