# ORDINARY-QUOTED-LOGDATA-001（普通双引号 logdata）

- 类别/状态：解析器兼容性差异；T-2445 分支已有语法实现。当前 #1171 后分支的读回结果与原生完全逐字节一致；独立增量审查/处置仍待完成，因此记录保持开放。
- 初始版本：T-2429 作者证据归档中的原始用例（SHA-256 `bf3600a6f70ebf02d3b63d3073ec7e38a5df580dc7a967348953a9d8067ced0b`）；实现分支起点 `88a6042fe69c2098a26ba3b8d2810babcd653547`。
- 范围：普通指令语法中双引号 `logdata` 动作值的解析；与 #1171 / RULE-MSG-RETAINED-LOGDATA-001 已接受值的截断问题分开。
- 原始用例：仅使用两个无副作用 GET/pass/log 标签，ID 10004（索引 1）与 10006（索引 3），见 `crates/modsec/tests/message_logging/quoted_logdata.rs`。历史 Rust `b89299c` 和 #1170 后 `89b658beabf699386e545f77e5a2d2a0231f82be` 均在指令语法处拒绝；原生 v3.0.17 接受。未使用其他原始规则或语料。
- 回归测试：`ordinary_nested_quoted_logdata_loads_runs_and_retains_value`、`unrelated_nested_message_quote_remains_rejected`、原始用例加载/匹配控制。当前头 `70d6992982274077f88ae2798dbac99fc221b8a8` 运行 `cargo test -p modsec --test message_logging quoted_logdata --locked`：3 项通过（190 项过滤）。
- 原生原始观测（归档 `ea216694-e1fd-4c9e-9218-cb1e30e01f56`，SHA-256 `bf3600a6f70ebf02d3b63d3073ec7e38a5df580dc7a967348953a9d8067ced0b`）：索引 1 保留 `logdata` 十六进制 `5c224d6574686f645c22203a205c224745545c222c205c2250726f746f636f6c5c22203a205c22485454502f312e315c22`；索引 3 为 `76616c75653d4745545c5c5c22656e64`。原生原始输出为 `native-1.stdout`、`native-3.stdout`；README 含源码/配置哈希和命令。此为作者归档结果，非独立重跑。
- #1171 后测量（归档 `e8b6c58c-1d32-4c83-972f-10d0e97dc812`，SHA-256 `b55841f571ea871b11b1ef2e552c5c153b9984dd45c5f25bb7814b2829435daf`）：分支公开 Rust API `9d9cd37b46d17e33ab563b6cb7c3d93e7c720122` 接受两条。ID 10004 保留数据十六进制 `5c224d6574686f645c22203a205c224745545c222c205c2250726f746f636f6c5c22203a205c22485454502f312e315c`（末尾 `22` 缺失）；ID 10006 与原生完全相同。该归档测量的真实 #1171 后主线 `2087e611f079c0377367fbfb8969befabb0a4a54` 在事务前拒绝两条，故不能推断其保留值。仅应用 #1171 生产改动的分离 scratch 组合版本精确保留两条，但它不是已发布版本。因此分支修复接受差异；索引 1 末字节读回问题由 #1171 单独负责。未声称其他端点结果。
- 输入、命令和边界：归档 README 列出 `measure.rs`、精确 `.conf` 输入及源码哈希、Rust `cargo run --offline --locked --manifest-path .../Cargo.toml -- ...` 命令，以及原生 `g++ -std=c++17 -Wall -Wextra ... $(pkg-config --cflags --libs modsecurity)` 和 `./native-controls ...`；`main.stdout`、`branch.stdout`、`composition.locked.stdout` 保存原始结果。均为公开 API、本地 v3.0.17、无副作用标签和合成 GET；无 sink、网络或外部目标。历史/原生原始输出复用而未重跑。初次客户端修正与构建细节见归档 README。
- #1170 索引 4，仅作文档补记：历史作者归档 `a3dd71e0-01bd-4a74-ac91-a4d7e7898bb3`（SHA-256 `f5ac5d0ed73a592d6c5ce95f51c7f25105e7ab0c094a4120ae8607fce5de26fb`）记载历史 `b89299c` 因非法动作列表拒绝；原生保留 ID 10007、msg 十六进制 `7072656669784745545c22737566666978`、空 data、无干预。后续归档 `82f0fcd0-0f9c-4aef-aab0-751bb2628d70`（SHA-256 `4c7d91adb575bd2b4bf7dfe59163943105e4e36870b56a247f383d78292fa74c`）验证实际 #1170 后端点 `89b658beabf699386e545f77e5a2d2a0231f82be` 接受，msg/data 相同且主机 200。原始文件 `index4-doc-before-historical.stdout`、`index4-doc-before-native.stdout`、`index4-doc-after.stdout`；本次未执行索引 4 规则。仅记录该端点已修复历史差异。
- 局限/待办：证据仅覆盖上述两个原始用例、良性合成标签及明确版本。原生接受嵌套 `msg` 控制而 Rust 拒绝；这是明确的范围外语法差异，并非兼容的拒绝。良性不完整声明也有差异。不能据此宣称普遍引号兼容；保留残余供后续分类。

## 当前头验证更新

分支头 `33e76c76adf066a8a4209847a3bef5cc4f25b99b`（已发布 PR #1178）的公开 API 字节保留测量采用上述作者归档；本次文档更新未重新运行该测量。在此精确源码版本上新运行的本地检查：

- `cargo test -p modsec --test message_logging quoted_logdata --locked`：3 项通过，190 项过滤。
- `cargo test -p modsec --test phase1 --locked`：103 项通过，包含实际 §2.1 三事务生命周期回归。
- `cargo build --workspace --locked`：通过。
- `cargo clippy --workspace --locked -- -D warnings`：通过。
- `cargo +nightly fmt --all -- --check`：通过。

这些是作者自测，不是独立审查或差分验证。索引 1 的保留末字节丢失及范围外嵌套 `msg` 语法仍明确开放；上述检查不构成修复或兼容性声明。

在作者头 `dec07a2cf60fb5491b960179da1be32926288622`，分组原始用例回归现在断言 ID 10004 和 10006 实际保留的 `logdata` 字符串（包括测得的末字节差异），而非仅断言规则匹配。上述定向测试、§2.1 集成测试、workspace 锁定构建、Clippy 和 nightly fmt 均已在此头重跑并通过。这仍是作者侧分支测量；可访问的干净主线检出 `359c99e6a0db4ef649176d9dbb502acbb4bd39a6` 及 #1171 后主线端点 `2087e611f079c0377367fbfb8969befabb0a4a54` 均在事务前拒绝这些声明，因此不声称主线保留字节结果。精确原始分支/主线/组合输出和客户端命令仍见 artifact `e8b6c58c-1d32-4c83-972f-10d0e97dc812`。

## 当前分支 #1171 后的最新测量

本节仅就当前分支取代上文旧分支的保留结果；较早的 `9d9...` 测量早于当前 #1171 基线。在 PR 分支头 `44d2d8a75f9ab7b69a3592e2bec09fe6b55ea806`，包含 #1171 的目标 `cf12c15271074db8283c3c12b6b9bc0f8db34a86` 是其祖先。使用独立公开 API 客户端分别测量当前分支和干净 `T-2461` 公共主线检出 `359c99e6a0db4ef649176d9dbb502acbb4bd39a6`（已核对 `git -C /opt/tasks/T-2461 rev-parse HEAD`）。客户端断言分支接受并保留两值，也断言干净主线拒绝；源文件、清单/锁文件及两份完整 stdout 位于 artifact `54e82a78-53b2-46a8-ad93-919a6c8c1a2a`，SHA-256 `82e92999fb27e74c9227463956bcd82ec2cba27393efbdc010f898fcfb6ec9aa`。

只使用同样两个已提供的无副作用 GET/pass/log 声明（ID 10004/10006），请求为 GET、HTTP/1.1。命令：`EXPECT_ACCEPT=1 cargo test --manifest-path /tmp/t2445-assertions/Cargo.toml --locked --offline --test readback -- --nocapture` (branch) and `EXPECT_ACCEPT=0 cargo test --manifest-path /tmp/t2445-assertions/Cargo.toml --locked --offline --test readback -- --nocapture` (clean main)；分支清单使用 `EXPECT_ACCEPT=1`，干净主线清单使用 `EXPECT_ACCEPT=0`；本地依赖分别指向 `/workspace/crates/modsec` 和 `/opt/tasks/T-2461/crates/modsec`。当前分支公开 `RuleMessage.logdata` 字节为：ID 10004 `5c224d6574686f645c22203a205c224745545c222c205c2250726f746f636f6c5c22203a205c22485454502f312e315c22`；ID 10006 `76616c75653d4745545c5c5c22656e64`。与此前归档的原生 v3.0.17 原始字节相同（artifact `d240ef3a-277e-4188-9585-9a3814e46acc`，SHA-256 `d3b1cc86fbedbb7a2a1f2848fa4cbcd882c845aa89b0899bcca5bf81a2bbbdd0` 中的 `archived-originals-native-1.stdout` / `archived-originals-native-3.stdout`）。本次未重跑原生；这是分支作者测量并复用原生作者证据，不是独立差分验证。

干净公共主线 `T-2461` 的 `359c99e6a0db4ef649176d9dbb502acbb4bd39a6` 在事务前拒绝两条声明（ID 10004 诊断字节 109、第二行第 93 列；ID 10006 字节 104、第二行第 88 列），因此不声称此端点的保留字节。该端点不是 PR 目标。较早记录的 #1171 后主线测量同样在事务前拒绝。当前分支结果证明 ID 10004 先前缺失的末尾 `22` 现已在 #1171 后分支保留；ID 10006 仍完全相同。范围和局限仍仅限这两个输入及上述端点；不宣称普遍引号兼容。嵌套 `msg` 和不完整声明残余仍开放，独立增量审查/处置也尚待完成。

精确当前头 `44d2d8a75f9ab7b69a3592e2bec09fe6b55ea806` 的检查（作者环境，继承 Cargo 设置，x86_64 Linux；未覆盖特殊 RUSTFLAGS）：`cargo test -p modsec --test message_logging quoted_logdata --locked`：3 项通过、190 项过滤；`cargo test -p modsec --test phase1 --locked`：103 项通过，含 §2.1；`cargo build --workspace --locked`：通过；`cargo clippy --workspace --locked -- -D warnings`：通过；`cargo +nightly fmt --all -- --check`：通过。独立端点比较命令及原始日志另存于上述 artifact。

在精确源码版本 `032fae6fc154fa83c484db3da5591b603368678b`（本双语差距记录更新提交）完成的验证：定向 quoted-logdata 集成测试 3/3 通过（`cargo test -p modsec --test message_logging quoted_logdata --locked`）；phase1 103/103 通过（`cargo test -p modsec --test phase1 --locked`）；锁定 workspace 构建通过（`cargo build --workspace --locked`）；workspace Clippy 通过（`cargo clippy --workspace --locked -- -D warnings`）；nightly 格式检查通过（`cargo +nightly fmt --all -- --check`）。本次仅文档提交，被测源码与该提交代码完全一致。

## 当前主线集成检查

Driver 授权集成当前公共主线 `63b1e3678b3f7fd4d1f9995f4a6f01494908e547`；合并冲突已解决并保存检查点。在源码版本 `70a43ee53e16c0cdaeb5c86225a6fe0c52cf22b1`，`cargo test -p modsec --test message_logging --locked` 通过（196 项），`cargo test -p modsec --test phase1 --locked` 通过（105 项），`cargo check -p modsec --locked` 通过，`cargo test --workspace --locked` 通过，`cargo clippy -p modsec --all-targets --locked -- -D warnings` 通过，`cargo +nightly fmt --all -- --check` 通过。相对当前主线唯一净源码变更仍为 `crates/modsec/src/statement.rs` 中生成的 `SecRule` action-payload 文法：仅允许 `logdata:` 后嵌套双引号，并保留嵌套 `msg` 明确拒绝覆盖。测试目标注册只是在现有分组二进制中合并当前主线与分支模块。该净差异未新增或修改 FFI、unsafe 块/impl 或 unsafe 函数；这是源码范围盘点，不是 Safety Agent 报告。集成合并带入的其他主线改动不属于 PR 净差异。上文的 #1171 后公开 API 测量仍是所述两输入作者测量，workspace 测试命令未重跑该测量。

## 在集成 PR 头 3f4fe80 重测

集成源码 HEAD 为 `3f4fe80d9e1e0229da28a05a1c3e8a62979180a2`；`git merge-base HEAD 63b1e3678b3f7fd4d1f9995f4a6f01494908e547` 返回 `63b1e3678b3f7fd4d1f9995f4a6f01494908e547`。我在此精确分支和独立检出的公共主线 T-2461（`359c99e6a0db4ef649176d9dbb502acbb4bd39a6`）上重新运行公共 API 读回客户端。分支上两个保留字节串未变；完整字节、准确命令及原始输出见 artifact `7f987f51-cdd5-4458-8da4-cb4aaab38f43`。公共主线在加载阶段拒绝两条规则（ID 10004 诊断字节位置 109；ID 10006 为 104），因此不对该端点声称有保留值。此为作者新测量，并非独立验证；原生结果仍复用归档证据。仅使用两条指定的良性输入。本记录结果不涵盖嵌套 `msg`、不完整声明或一般文法等价性。

针对集成主线的净差异，`git diff --name-status 63b1e3678b3f7fd4d1f9995f4a6f01494908e547...HEAD` 仅列出 `statement.rs`、分组的 `message_logging` 测试及双语文档/差距记录。唯一生产源码差异为生成的 SecRule action-payload 文法。净差异不再包含 `evaluate.rs`、`compile.rs`、`fields.rs`、`lib.rs`、`transformations.rs` 或 detector 代码。故相对实际集成主线父提交，本 PR 不改变 evaluator 分发、`detect_sqli`/`detect_xss` 可达性或其不变量；先前审查提到的 evaluator 变化已属于集成主线基线。解析器改动不涉及 unsafe 函数/块/impl 或 FFI。这是直接源码与可达性盘点，不是 §6.4 Safety Agent 证据。

## 精确当前 PR 头 7cba2aad

在当前 PR 头 `7cba2aad36f24e942663991ed0337c24724c0ae3`（基线 `abbd6b7a815a64c21fc8f2d492afd6270aaac71b`，包含 #1171 所在目标 `cf12c15271074db8283c3c12b6b9bc0f8db34a86`）上，我重新运行独立公开 API 保留字节客户端，分别测试此分支及干净 T-2461 主线 `359c99e6a0db4ef649176d9dbb502acbb4bd39a6`（通过 `git -C /opt/tasks/T-2461 rev-parse HEAD` 核实）。精确测试源、清单/锁文件及两端原始 stdout 保存于 artifact `5cff8f84-8a6f-4f50-ba4d-21d1a1366506`（SHA-256 `11a4983035ac2963dcdaa5d0c27edd2d6f6bb3be0ea69581b29be70227b10589`）。在 `/workspace` 执行的命令为 `EXPECT_ACCEPT=1 cargo test --manifest-path /tmp/t2445-assertions/Cargo.toml --locked --offline --test readback -- --nocapture`（清单依赖指向 `/workspace/crates/modsec`），以及将 `EXPECT_ACCEPT=0` 并使用相应依赖 `/opt/tasks/T-2461/crates/modsec` 的同一命令。仅使用两条已提供的良性无副作用 GET/pass/log 声明（ID 10004、10006）。此精确分支头的公开 `RuleMessage.logdata` 保留 ID 10004 字节 `5c224d6574686f645c22203a205c224745545c222c205c2250726f746f636f6c5c22203a205c22485454502f312e315c22`，以及 ID 10006 字节 `76616c75653d4745545c5c5c22656e64`；二者与上文所引归档的原生 v3.0.17 字节一致。原生结果是复用的作者证据，本次未重跑，也不是独立确认。干净主线在加载阶段拒绝两条规则（ID 10004 诊断字节 109 / 第 2 行第 93 列；ID 10006 字节 104 / 第 2 行第 88 列），因此不声称该端点保留字节。此结论仍仅限作者测量的指定输入，并非一般语法等价；嵌套 `msg` 与不完整声明差异仍开放。

在同一精确分支 SHA 上，`cargo test -p modsec --test message_logging --locked` 通过 199 项；`cargo test -p modsec --test phase1 --locked` 通过 105 项（含 §2.1）；`cargo build --workspace --locked`、`cargo clippy --workspace --locked -- -D warnings` 及 `cargo +nightly fmt --all -- --check` 均通过。这些作者自测与独立审查及原生差分证据相互独立。
# 当前已发布头 a8804c1 的验证

上文 post-#1171 公共 API readback 证据采集于 `7cba2aad36f24e942663991ed0337c24724c0ae3`，早于后续集成提交。期间 logdata 文法和分组回归未变化：`git diff 7cba2aad36f24e942663991ed0337c24724c0ae3..a8804c1e2189b838884708b6a71f93e3f34482ae -- crates/modsec/src/statement.rs crates/modsec/tests/message_logging.rs crates/modsec/tests/message_logging/quoted_logdata.rs` 为空。因此 artifact `5cff8f84-8a6f-4f50-ba4d-21d1a1366506` 中的原始公共 API 观测、精确输入和命令仍是针对相同生产及测试源码的最新测量，并非声称在 `a8804c1` 重新执行。

在精确源码 HEAD `a8804c1e2189b838884708b6a71f93e3f34482ae`、Linux x86_64、继承 Cargo 设置及锁定依赖下重新验证：

- `cargo test -p modsec --test message_logging --locked`：202 项通过。
- `cargo test -p modsec --test phase1 --locked`：106 项通过，含 §2.1 的 `three_independent_transactions`。
- `cargo build --workspace --locked`：通过。
- `cargo clippy --workspace --locked -- -D warnings`：通过。
- `cargo +nightly fmt --all -- --check`：通过。

§6.4 可达性说明：相对集成主线 SHA `63b1e3678b3f7fd4d1f9995f4a6f01494908e547` 的源码差异还包括本任务解析器/测试/文档之外的较广变更。本任务解析器变更仅限生成式 `SecRule` action-payload 文法，没有新增或修改 `unsafe`、FFI 或调用现有 detector unsafe 区域。扫描到的既有 unsafe 位置为 `detector.rs`（`unsafe extern` 及两处调用）和 `header_bridge.rs`（`unsafe extern`）；本解析器改动未新增 unsafe block/impl/function。此源码清单不是 Safety Agent 报告，也不证明更广泛 evaluator 改动的安全性。Reviewer/Merger 必须评估这些改动并取得适用的精确 HEAD §6.4 证据；本记录不声称该要求已满足。
