# T-1762 public Rust observation supplement / Rust 公共观测补充

Participating implementation Designer agent-4248; **not independent verification**.
Engine source revision: `53088c7faff9749512073a43ca8397886f7c226e` (the assigned PR snapshot, not moving main). Primary checkout unchanged; all source work and execution occurred in `/tmp/t1762-supplement/checkout`, populated by `git archive` of that revision. No production changes, FFI, unsafe, new crates or lockfile changes. Source-only delivery: no compiled executables. The author may commit the source and evidence to PR #896 after inspecting it.

## Reproduce

`bash run.sh /path/to/repository` creates a new scratch source tree at the exact recorded SHA, injects the supplied example source, runs the locked checks separately, then runs Rust against the bundled physical fixtures and compares against the **already saved** native captures. It does not rerun native. Optional second argument explicitly selects a newer author revision; those new results must not be attributed to this old SHA. Existing native provenance/license/advisory/source records are in `fixtures/`; they are preserved evidence, not newly performed native work. No new dependency versions were introduced. No claim of a fresh complete registry/advisory audit is made. Use the existing PR dependency/source admission evidence for this unchanged lockfile.

Executed commands (scratch tree; stable default toolchain, debug configuration, `RUSTFLAGS='-D warnings'` on build/test/Clippy; versions in evidence/toolchains.txt):

|Step|Command|Outcome|
|---|---|---|
|Build|`cargo build -p modsec --example t1762_observe --locked`|passed|
|Tests|`cargo test -p modsec --example t1762_observe --locked`|2 passed: absent/empty with borrowed caller key; unsupported MATCHED_VAR host selectors|
|Formatting|`cargo +nightly fmt --all -- --check`|passed after formatting new source|
|Clippy|`cargo clippy -p modsec --example t1762_observe --locked -- -D warnings`|passed|
|Replay|`./target/debug/examples/t1762_observe verification/paired/T-1762-native`|passed: all 18 configs loaded, 8 fresh ordered transactions each|
|Comparator|`python3 ../compare.py verification/paired/T-1762-native ../evidence/rust-raw.tsv ../evidence`|passed: includes rejection controls for swapped message order, changed message, missing-vs-empty and error-vs-absence|

The comparator was tightened to assert native LOAD/URI success. Its intermediate glob included `raw/build.txt`, producing StopIteration; an attempted nonexistent stderr filename also failed. It now enumerates exactly `rules/*.conf` and corresponding raw files; the final comparison reran successfully. These harness failures did not invalidate successful Rust build/tests/fmt/Clippy. Final logs and file checksums are preserved. Workspace tests are not claimed: this is an auxiliary replay-only supplement with no product edits.

## Observations and comparison

120/144 transactions agree in **all compared fields**. 24 transactions differ: 8 each independent, standalone, protected_count; 128 field differences. These are differences, never compatibility passes. All native phase results succeed. Rust headers return `State(MissingVariable("MATCHED_VAR"))` in those three configs; body returns `State(PreviousExecutionFailed)`. Consequently independent/standalone also lack later plum messages and observed assignments. See normalized.json per transaction/phase/field, retaining both actuals plus differences. No product behavior was changed to hide these divergences.

Rust captures fresh/header/body TX readbacks for the union of all assigned fixture keys: fruit, hit, later, observed, unexpected, readback, **target**. Keys are caller-owned String values borrowed for `tx_get`, not leaked/static keys. A missing value is `-`, an empty value is empty hex; every present byte string is encoded as hex. The two dedicated tests ensure these states are not conflated. All six keys available in the saved native captures are compared at every stage; target is additionally captured but **unpaired**, since the saved native source did not read target. No public TX enumeration is assumed.

Every stage has an explicit snapshot terminator and ordered message list, including empty lists. Rust `messages()` is zipped with public `message_contexts()` (phase, occurrence order), and original optional msg/logdata bytes are retained. `Observer::on_rule_context` records actual evaluated rule IDs/results, including nonmatches. `on_log_delivery` records ordered host messages, separately from retained lists. All saved native retained-message sequences (headers/body) and host-message sequences are compared for ID/message/data/order. Native public strings erase the absent-vs-empty msg/logdata distinction, so only that display comparison projects Rust None to empty string; raw optional Rust values remain separate. TX absence is NEVER normalized to empty. Native has no saved per-rule nonmatch trace, so the Rust rule trace is raw evidence, not invented equivalence. Neither the three native return codes nor the saved URI_RESULT is treated as a Rust numeric result; normal continuation is compared semantically, with Rust exact typed errors retained.

Native MATCHED_VAR/MATCHED_VAR_NAME readbacks are saved in fixtures/raw but Rust public `readback` rejects those selectors (tested). No internal API or instrumentation is used. Rust Request attaches URI/method/protocol and literal endpoint metadata before `process_connection`; there is no separate Rust processURI call or return. These are explicit API/capture limitations, not matches. No rule fixtures, inputs, IDs, expected product outcomes, or native results are modified. No network/traffic, environment dumps, secrets or security testing.

## 中文

这是参与实现的补充证据，不是独立复验。引擎版本固定为上述完整 SHA；主检出没有修改，所有工作在临时源码树内进行。交付只有源码、原始输入、既存原版结果和 Rust 原始/规范化结果，没有二进制文件、新依赖或生产修改。`bash run.sh 仓库路径` 可在新临时目录按锁定依赖复现；不会重跑原版。

构建、2 项测试、nightly 格式检查、Clippy 分别通过，命令和日志如表。比较器曾因包含 build.txt 和错误的 stderr 路径失败，修正后重跑通过；这不否定已经成功的 Rust 检查。没有声称运行全工作区测试或新进行完整依赖公告审计；既存原版来源/许可证/公告记录保留在 fixtures。

18 配置各 8 个按原顺序的新事务，共144。120 个事务在实际可对齐字段上一致；independent、standalone、protected_count 各8个事务不同，共128个字段差异，明确不能算兼容通过。Rust 头阶段 MissingVariable，体阶段 PreviousExecutionFailed；因此部分后续消息和 observed 赋值也缺失。

每阶段读取全部7个适用 TX 键，包含 target；原版保存了其中6键，可逐项比较，target 仅有 Rust 数据，明确未配对。借用调用方 String 键；缺失和空值严格区分并有测试。记录规则观察回调、消息上下文、保留消息顺序、宿主日志投递以及显式空列表；比较原版可见的 ID/消息/数据/顺序。原版字符串无法区分缺失/空消息字段，只有显示投影将 Rust None 转为空字符串，原始可选值仍保留，TX 不做该归一化。

原版未记录不匹配规则轨迹、target 或消息字段可选性，所以不声称这些字段相同。Rust 公共 readback 不支持 MATCHED_VAR/NAME，测试已确认；URI 通过 Request 设置，没有单独 processURI 返回。这些是限制，不伪造匹配。没有插桩、网络流量、安全测试、私密数据或环境转储。请作者检查后将补充源码和证据加入 PR。

## Packaged reproduction acceptance / 打包复现检查

The final `run.sh` was actually executed from the delivery bundle against `/workspace` at the recorded revision into a second fresh source directory (`/tmp/t1762-supplement/reproduction`). It completed successfully: locked build, both Rust tests, nightly formatting, Clippy and all 144 replay/comparison records. Both raw Rust output and normalized JSON were byte-identical to the initial scratch run. Separate second-run check logs are under `evidence/reproduction/`. This reproduces Rust only; native was not re-executed.

最终打包脚本已实际在第二个全新源码目录成功执行：锁定构建、两项测试、nightly 格式、Clippy 和144条配对记录全部完成。原始 Rust 输出及规范化 JSON 与首次结果逐字节一致；第二次各检查日志单独保存。未重跑原版。
