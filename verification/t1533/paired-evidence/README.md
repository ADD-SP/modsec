# T-1533 / #805 paired public-API measurement — participating design

## Current-head addendum (2026-12-16)

The historical paired run below used Rust revision `ea8edae...` and is not
current-head evidence for its six repeated-bare cases. On PR head
`c1821bb5bc615a594367cec4730f92ce6f8be77c`, `cargo test --locked -p modsec
--test action_update` ran 23 tests successfully. In particular,
`repeated_bare_metadata_updates_preserve_native_single_operand_bytes` loads
each of the six committed physical fixtures (msg/tag × LF/CRLF/no-final-EOL),
executes a matching GET, and asserts the full observed metadata bytes. The
native observations in `native.observations.json` and `native.raw` show native
acceptance and the same literal-continuation metadata for these files. The
current Rust result therefore agrees with those six native observations; the
old statement below that Rust rejects them is superseded. The separate ordinary
following-declaration controls remain rejected by both engines, as tested by
`bare_metadata_update_followed_by_declaration_is_rejected`.

Current-head validation commands: `cargo test --locked -p modsec --test
action_update` (23 passed), `cargo test --locked --workspace` (passed),
`cargo clippy --locked --workspace --all-targets -- -D warnings` (passed), and
`cargo +nightly fmt --all -- --check` (passed). These are author checks, not
independent review. The six repeated cases are independently tested by the
current-head reviewer receipt recorded on PR #805.

### 当前提交补充记录（2026-12-16）

下方历史配对运行使用 Rust 提交 `ea8edae...`，不能作为六个重复裸操作数用例的
当前提交证据。在 PR 提交
`c1821bb5bc615a594367cec4730f92ce6f8be77c` 上，
`cargo test --locked -p modsec --test action_update` 实际运行并通过 23 项测试。
其中 `repeated_bare_metadata_updates_preserve_native_single_operand_bytes` 加载
六个已提交物理夹具（msg/tag × LF/CRLF/无末尾换行），执行匹配的 GET，并断言完整
可观察元数据字节。`native.observations.json` 与 `native.raw` 记录原版接受这些文件并
观察到相同字面续接元数据。因此当前 Rust 测试结果与六项原版观察一致；下文称 Rust
拒绝它们的旧结论已被此补充记录取代。独立的“后续普通声明”对照仍由两端拒绝，
并由 `bare_metadata_update_followed_by_declaration_is_rejected` 测试。

当前提交验证命令：`cargo test --locked -p modsec --test action_update`（23 项通过）、
`cargo test --locked --workspace`（通过）、`cargo clippy --locked --workspace
--all-targets -- -D warnings`（通过）、`cargo +nightly fmt --all -- --check`
（通过）。以上为作者自测，不替代独立审查；当前提交六项重复用例另有 PR #805
上的独立审查收据。

## English

Measured Rust revision: ea8edae322c816ce685e2eb65a50f2a05f28753a.
Date: 2026-12-16. This is author-side design evidence, NOT independent review,
acceptance, a merge recommendation or a product test suite. No product edits.
Only a temporary public Rust consumer example was added to the disposable scratch
checkout. The primary task checkout was not modified. No project dependencies
were added or changed. Cargo.lock is preserved byte-for-byte.

Reference: unchanged local public ModSecurity v3.0.17. All 96 physical inputs
were passed by identical path to Engine.load_file and native loadFromUri; input
SHA-256 records are in inputs.sha256. They are exactly the committed
verification/t1533/fixtures files. No trimming, newline conversion or input
substitution. Each accepted ruleset was reused for three independent transactions:
GET /fruit (positive), POST /fruit (miss), GET /fruit (fresh), Host fruit.invalid.
No sockets or external traffic. Both clients read only public rule messages after
the request-header phase. Rust records its public phase Result; native records
public connection/URI/request-header integer returns.

Results:
- 96 files: original accepts 66, Rust accepts 60; load acceptance agrees on 90.
- Both accept 60 files: ordered rule IDs, message text, data and tag lists agree
  exactly for all three transactions (180 paired observations). Empty native
  message/data and absent Rust message/logdata are normalized to empty strings;
  no other metadata normalization. LF and CRLF remain part of values.
- Both reject 30 files. All ordinary following-declaration bare forms and missing
  operands in this set reject on both sides. Error text is retained, not compared
  byte-for-byte.
- Six differences, exclusively bare-repeated-{msg,tag}-{lf,crlf,noeol}.conf:
  original accepts and retains the literal second declaration inside the first
  metadata value; Rust rejects with typed RuleAt/Syntax diagnostics.
  This is not a pair of clean updates and is not generalized to other inputs.
- Single terminal bare msg/tag accepts on both sides with all three endings.
  Empty original msg becomes cherry plus exact terminal LF/CRLF (or plain cherry
  without final newline). An existing apple msg stays authoritative.
  Bare tag appends cherry plus the exact ending after any existing plum.
- Quoted controls, quoted repeated updates, absent-target controls and baseline
  controls agree. Following ordinary rules in quoted controls retain their records.
- Every accepted Rust request-header call was Ok(Continue); every accepted native
  stage return was 1. Every POST miss has zero records; fresh GET equals positive.
  Native executes 198 transactions; Rust executes 180 because six files reject.

Concrete saved counterexamples:
bare-repeated-msg-lf.conf:
  native id 42380 message = "apple\nSecRuleUpdateActionById 42380 msg:cherry\n"
  native tags = []; Rust rejects at line 3 (Syntax).
bare-repeated-tag-crlf.conf:
  native id 42380 message = ""
  native tags = ["apple\r\nSecRuleUpdateActionById 42380 tag:cherry\r\n"]
  Rust rejects at line 3 (Syntax).
The displayed escapes denote actual LF/CRLF in decoded JSON, not literal slashes.

Reproduction (scratch checkout required):
  git checkout ea8edae322c816ce685e2eb65a50f2a05f28753a
  cd <extracted paired805 directory>
  MODSEC_CHECKOUT=<absolute scratch checkout> ./reproduce.sh
The script adds only the temporary example in that scratch checkout. It builds
with RUSTFLAGS="-D warnings", cargo build --locked --offline -p modsec
--example t1533_pair, runs the binary on fixtures/*.conf, builds the native
public client with g++ -std=c++17 -Wall -Wextra and pkg-config flags, then runs
both comparison scripts. Version/environment/lock hash: environment.txt and
native-environment.txt. These files describe the actual run, not another head.
If an image uses CARGO_TARGET_DIR, adjust the binary path in reproduce.sh.

Separate measured steps (all same Rust revision):
- Rust consumer/affected library build, locked/offline, -D warnings: exit 0.
- Rust 96-file public API execution: exit 0; raw rust.raw, rust.stderr (empty).
- Native C++ build: exit 0; native-build.stderr empty.
- Native 96-file public API execution: exit 0; native.raw and native.stderr.
- Native prior-measurement comparison: exit 0; every load integer and transaction
  record exactly reproduces committed native.observations.json.
- Paired parser/comparison: exit 0; comparison.stdout, paired.json and
  rust.observations.json. Both fresh and miss patterns checked from actual output.
- Complete reproduce.sh rerun: exit 0.
- Product tests, workspace tests, Clippy and formatting: NOT RUN; assigned to
  author, not duplicated. No claims about those separate checks.

Sources/license/published records:
Reference release archive SHA-256 is
f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
source-integrity.txt confirms scanner/parser/msg/tag source files match that
archive. Installed library SHA-256 and runtime version are preserved.
LICENSE.modsecurity records Apache-2.0. This is scratch-only reference use, not
a production dependency. Prior native report already records its read-only
published-advisory metadata check; that report is copied as
prior-native-measurement.md. No new external requests or advisory experiments.
No Cargo dependency/version changes: registry-age checks are inapplicable;
cargo audit/deny were not run (optional). All files use existing locked graph.

Limits: ordinary fixed fruit metadata only, this exact revision and 96 inputs.
No conclusion about other syntax, stages, runtime collections or general
compatibility. Six explicit repeated-bare counterexamples remain in this data.
No independent conclusion is offered.

## 中文（相同范围）

Rust 实测提交为 ea8edae322c816ce685e2eb65a50f2a05f28753a，日期 2026-12-16。
这是参与设计者给作者的配对实测材料，不是独立审查、验收、合并建议或产品测试。
未修改主工作区及产品代码；只在一次性 scratch 检出中加入临时公开 API 消费程序。
没有增改依赖，Cargo.lock 原样保留。

原版为本地未修改的公共 ModSecurity v3.0.17。两端加载相同路径的 96 个完整物理
文件，保留 LF、CRLF 和无末尾换行；inputs.sha256 固定其字节。文件与已提交的
verification/t1533/fixtures 完全相同。每个接受的规则集依次用于三个独立事务：
GET /fruit、POST /fruit、GET /fruit，Host 为 fruit.invalid。无网络连接。
请求头阶段后直接读取公共消息；原版还记录连接、URI、请求头阶段整数返回值，
Rust 记录公开请求头阶段 Result。

96 个文件中原版接受 66 个，Rust 接受 60 个；90 个文件加载接受/拒绝一致。
共同接受的 60 个文件中，三个事务共 180 对记录的规则 ID、消息、数据、标签及
顺序完全一致。仅把原版空消息/数据与 Rust 缺省消息/logdata 映射为空字符串，
不裁剪任何换行。30 个文件两端均拒绝，包括本组裸更新后跟普通声明以及缺少
操作数的输入；保留报错但不要求措辞逐字一致。

六个不同文件全部是 bare-repeated-{msg,tag}-{lf,crlf,noeol}.conf：
原版接受，并把第二条声明原文和换行保留在首个元数据值中；Rust 在第 3 行返回
RuleAt/Syntax。不能将其解释为两条干净更新，也不推广到其他输入。
上述英文两条具体反例和 paired.json 保留精确结果。

终止文件的单个裸 msg/tag 三种结尾在两端均接受。空消息被更新为 cherry 加原始
LF/CRLF，无末尾换行则仅 cherry；已有 apple 消息仍优先。标签在已有 plum 后追加
cherry 及原始结尾。双引号、重复双引号、缺失目标和基线对照一致；双引号对照中的
后续普通规则消息保留。全部接受的 Rust 请求头结果为 Ok(Continue)，原版阶段
返回值均为 1；POST 均无消息，新 GET 与首个 GET 一致。原版共 198 个事务，
Rust 因六个文件拒绝而共 180 个事务。

在固定提交 scratch 检出中，解包后设置 MODSEC_CHECKOUT 并运行 reproduce.sh 即可。
Rust 锁定离线构建（-D warnings）、96 文件运行、原版 C++ 构建及运行、与先前
原版数据逐条核对、配对脚本和完整重跑脚本均实际退出 0。命令、版本、环境、
完整输入、原始输出及解析结果全部留存。产品测试、工作区测试、Clippy 和格式
检查未执行，由作者负责，不重复，也不将它们声称为通过。

原版归档哈希、安装库哈希及版本、源码一致性和 Apache-2.0 许可证均保留。
先前原版报告的公开 advisory 元数据只读检查随报告附上，本轮未新增外部请求。
没有 Cargo 版本变更，不适用新增版本年龄检查；未运行可选 audit/deny。
本材料只描述固定提交上普通水果元数据 96 个输入；六个连续裸更新反例仍存在，
不提供独立结论，不声称其他语法或阶段已兼容。
