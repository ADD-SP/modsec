# KEYED-REQUEST-TX-EFFECT-PAIRING-001

## English

Status: Rust implementation and permanent regression added at `c26c8cf7ba31be89229a60fe02e4e5bfd8faa7d1`; native fixture was rerun during this turn, but the public Rust client was not paired against it in a fresh pre/post execution; paired result remains incomplete. Public initiating evidence is #798 comment 7758565028, including the exact client/config/input sources and report of native-versus-Rust mismatch: reverse replay now places native values in final TX, but Rust still retains the opposite duplicate candidate's name and emits a crossed name/value trace. This is distinct from the older singular direct retained multi-key context discrepancy described in that comment; the code change here only affects downstream scalar TX replay, not direct selection.

The generic fix reverses each complete `(value, matched_name)` candidate within each case-insensitive keyed REQUEST_HEADERS name group. It does not reverse unrelated key slots or alter count, direct retained metadata, response or unkeyed selectors. Regression uses ordinary synthetic fruit labels and pass/log actions, both duplicate orientations, exact ordered trace, and final TX name and value.

Command `cargo test -p modsec --test keyed_request_header_candidate_setvar --locked` passed (4 tests), including new association test. Workspace locked warning-denied build, workspace tests/doctests, all-target Clippy `-D warnings`, and nightly fmt passed at this head. During this turn, `bash verification/gaps/KEYED-REQUEST-TX-REPLAY-001/native-evidence/reproduce.sh` recompiled the bundled native client against installed v3.0.17 and passed native assertions for none and lowercase (10 transactions/114 messages each). This confirms the native fixture remains reproducible, not the new Rust pairing fix: the exact public Rust client was not freshly run on both pre-fix and post-fix revisions against identical physical files. Do not treat this native-only rerun or Rust regression as a complete paired conformance result. No FFI, unsafe, dependency, policy/security or external traffic changes.

## 中文

状态：Rust 实现及永久回归已提交于 `c26c8cf7ba31be89229a60fe02e4e5bfd8faa7d1`；针对原版的配对复测仍待完成。起始证据为 #798 评论 7758565028，其中包含确切客户端、规则、输入源及原版与 Rust 的差异报告：逆序重放已使最终 TX 值一致，但 Rust 仍把重复候选的名称与另一候选的值配对，导致名称/值轨迹交叉。此问题不同于该评论记录的既有直接保留多键上下文差异；本修复只作用于下游标量 TX 重放，不改直接选择。

通用修复在每个大小写不敏感的 keyed REQUEST_HEADERS 名称组内，完整逆序 `(value, matched_name)` 候选；不逆序无关键槽位，也不改变计数、直接保留元数据、响应或无键选择器。回归使用普通合成果实名及 pass/log，覆盖两种重复输入方向、精确有序轨迹及最终 TX 名和值。

`cargo test -p modsec --test keyed_request_header_candidate_setvar --locked` 通过（4 项，含新关联断言）。本提交的锁定 workspace 禁警告构建、workspace 测试/文档测试、全目标 Clippy `-D warnings` 和 nightly fmt 均通过。作者尚未针对精确公开用例矩阵重新运行 v3.0.17 前后配对对照；Rust 回归不能视为独立兼容性证据。未改 FFI、unsafe、依赖；无策略/安全测试或外部流量。
