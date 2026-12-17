# Terminal bare numeric metadata / 终端无引号数字元数据

## English

Task T-2514 repairs the conditional-rule scope of T2487-002, independently observed in public PR #1197 comment #7817538103. Baseline: `664990acaf88887cc9ebf93dfe6aa3e7e1025bff`. Initial product checkpoint: `a7a1ffdb5` (checkpoint `0fa6dcf9a313b9a57dcd313b4e6603045a3396a3` also retains initial raw evidence). This is offline ordinary functional QA only: synthetic method/fruit metadata and pass/log examples, no traffic, official suites, CRS, instrumentation or security exercises.

### Root cause and design

The released scanner `/opt/modsecurity-3.0.17/src/parser/seclang-scanner.ll` lines 442, 556–557 and 577–578 defines unquoted accuracy/maturity with `FREE_TEXT_QUOTE`: the token excludes apostrophes, **not commas, outer double quotes or newlines**. `Accuracy::init`/`Maturity::init` use `std::stoi`, accepting a decimal prefix. Consequently the first bare numeric operand can absorb suffix `log`/`nolog`, another bare metadata spelling, and subsequent `SecDefaultAction` declarations through EOF. They are operand text, not independently executed actions/configuration. This explains both the original late-nolog discrepancy and the independent early-default/suffix-nolog discrepancy; it is not a special metadata logging override or a shared numeric field.

A generated PEG rule recognizes this terminal, apostrophe-free numeric path. The loader maps its operand boundary back to original source bytes and checks the remaining document for apostrophes. It retains only the actual action prefix and stops loading the absorbed suffix. Existing lowering supplies implicit phase/default/log choices. There are no ID-, fixture- or expected-output-specific branches. Quoted and apostrophe-containing paths retain existing handling; this increment does **not** claim full native scanner compatibility, nonterminal apostrophe recovery, SecAction/default-action numeric framing, Include/composed-source physical EOF equivalence, or general quoting compatibility.

### Inputs and observations

`native.cpp` and `rust.rs` are public API clients. `native.raw`, `rust-before.raw`, `rust-after.raw` retain the 128-case matrix: 16 action spellings × absent/phase-1 log/phase-1 nolog/phase-2 log default × preceding/following placement. The absent-default placement duplicates are deliberate deterministic controls, not random counts. Both accept 104 and reject 24; 312 independent GET/POST/GET transactions complete normally without intervention. After repair all log-presence/count, rule association and numeric message metadata agree (136 log records). Baseline had 36 transaction log-presence differences, indexed in `before-differences.txt`. Quoted controls, both numeric orders, prefix log/nolog, suffix log/nolog, no default, mismatches and invalid/non-numeric/overflow/quoted-boundary cases are included. Raw native IDs/timestamps remain untouched; comparison uses ordered case/transaction positions and rule ID, not nondeterministic log prose. The existing default configuration disables audit logging.

Original minimal input remains unchanged in `../gaps/T-2487-unquoted-late-log.json` and `../metadata-defaults/` evidence. `original-matrix-after.raw` reruns all 96 original configurations through both public clients, including that exact input and the original quoted controls. Earlier raw evidence is not overwritten. `summarize.py` validates the new matrix, not full compatibility.

### Prior regression correction (no assertion removed)

The repository-authored test `message_logging::rule_messages::accuracy_maturity_accept_numeric_prefixes_via_public_loader_and_projection` at the baseline expected two message records from two consecutive apostrophe-free bare-numeric rules. Its exact combined input is retained in `numeric-prefix.cpp`, `numeric-prefix.rs` and the new permanent `bare_numeric_prefix_owns_following_apostrophe_free_rule` test. `numeric-prefix-native.raw` shows native load count 1 and only ID 886/accuracy 12/maturity 0; `numeric-prefix-rust-before.raw` shows the old Rust two-record result. The baseline observation was separately reproduced in a default isolated container pinned to the exact baseline. `numeric-prefix-rust-after.raw` shows ID 887 absent and only ID 886. The new regression asserts retention, absence, full count/ID/numeric values and POST/GET/POST isolation. Both old numeric-value assertions (12/0 and 9/0) remain in the original test, now with independent single-rule loads plus explicit one-record assertions. No official input or expectation changed; no other existing regression assertion changed.

### Reproduction and validation

From repository root:

```sh
bash verification/implicit-metadata-log/reproduce.sh /tmp/t2514-observations
python3 verification/implicit-metadata-log/summarize.py /tmp/t2514-observations
cargo test -p modsec --locked --lib terminal_numeric_tests
cargo test -p modsec --locked --test default_action_groups --test message_logging --test phase1
cargo build -p modsec --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
```

`environment.txt` records versions, package flags and official source archive checksum. Native runtime reports ModSecurity v3.0.17 (Linux), pkg-config reports 3.0.17; no native modification. Inherited Linux target flags are retained (including warnings denial); the absence of an environment RUSTFLAGS override does not disable Cargo target configuration.

Local affected tests: 2 generated-grammar unit tests passed; grouped default-action tests 56 passed/2 existing optional CRS-dependent ignored; message logging 204 passed; phase1 106 passed, including §2.1. Raw outputs: `unit.raw`, `targeted.raw`. The initial product-only run exposed the contradicted old multi-rule expectation; the subsequent test correction and rerun passed. Formatting was applied with nightly. Final exact-head clean-checkout build/targeted+workspace tests/Clippy/nightly formatting will be reported separately in the PR with commands, revision, configuration and independent exit statuses. Earlier successes are not invalidated by the initial test failure.

No dependencies, public API, FFI or unsafe code/contracts changed. Direct and indirect §6.4 inventory is empty: the new path retains an existing safe action prefix and removes native-consumed suffix statements; no project-written unsafe implementation/invariant changes, and all retained execution/readback paths were already reachable through ordinary quoted metadata. This is a scope assessment, not a Safety report or proof. Independent review and integrated verification remain necessary; T2487-002 is not closed by author self-tests.

## 中文

T-2514 修复 T2487-002 的条件规则范围（公开 PR #1197 评论 #7817538103 独立确认）。基线为 `664990acaf88887cc9ebf93dfe6aa3e7e1025bff`；首次产品提交为 `a7a1ffdb5`，检查点 `0fa6dcf9a313b9a57dcd313b4e6603045a3396a3` 亦保留初始原始证据。仅进行离线普通功能测试：合成方法/水果元数据及 pass/log，不涉及流量、官方套件、CRS、插桩或安全实验。

官方扫描器的无引号 accuracy/maturity 使用 `FREE_TEXT_QUOTE`，排除单引号，却不排除逗号、外围双引号或换行；动作通过 `std::stoi` 读取数字前缀。因此第一个无引号数字操作数可一直吸收后置 log/nolog、其他无引号元数据以及后续默认指令到 EOF。这些内容属于操作数文本，不是独立动作或配置；并非特殊日志覆盖或共享数字字段。相关源码位置见英文部分。

新增生成式 PEG 规则识别终端无单引号路径，加载器将边界映射回原始字节，检查文档余部没有单引号后，仅保留真正的动作前缀，并停止加载已被吸收的后缀。仍复用现有隐式阶段及默认日志路径，不识别测试 ID 或文件。带引号及包含单引号的既有路径不变。本次不宣称完整扫描器、非终端单引号恢复、SecAction/默认动作数字边界、Include/组合来源物理 EOF 或通用引号兼容。

128 组确定性矩阵为 16 种动作写法 × 四种默认值 × 前后位置；无默认值的重复位置是控制项，不计随机数量。两端接受 104、拒绝 24；312 个独立 GET/POST/GET 事务正常完成且无干预。修复后日志有无、数量、规则关联及数字消息元数据全部一致（136 条日志）；基线存在 36 个事务日志差异，详见 `before-differences.txt`。覆盖数字顺序、带引号控制、前后置 log/nolog、缺省值、不匹配及无效/溢出/引号边界。原始时间与随机 ID 不改写，按顺序与规则 ID 关联，不比较非确定性措辞；审计日志关闭。原始最小用例及旧证据保持不变，`original-matrix-after.raw` 重新执行全部原 96 组。

基线仓库自写测试错误地假定两个连续无单引号数字规则产生两条记录。完整输入、官方一条记录结果、旧 Rust 两条记录结果、新 Rust 一条记录结果均保存在 numeric-prefix 文件中。基线 Rust 在固定原基线的隔离默认容器另行重现。新的永久测试检查规则 886 保留、887 不存在，数量、ID、12/0 数值及 POST/GET/POST 隔离；旧测试的 12/0 与 9/0 两组数值断言均保留，改为分别加载并增加单条记录断言。未修改官方用例，也未改动其他既有回归断言。

复现命令与版本、配置见英文部分及 environment.txt；使用未经修改的本地 3.0.17 公开 API，保留继承的 Cargo 配置。局部测试：生成式语法单测 2 项通过；默认动作组 56 项通过、2 项既有可选 CRS 测试忽略；消息日志 204 项通过；phase1 106 项通过，含 §2.1。原始输出见 unit.raw、targeted.raw。最初失败仅为上述旧预期，修正并复跑通过；最终精确提交的干净检出构建、定向/工作区测试、Clippy 与 nightly 格式检查将在 PR 分项记录。

未变更依赖、公开 API、FFI 或 unsafe 契约；直接及间接受影响的项目自写 unsafe 对象清单为空。新路径只保留既有安全动作前缀并删除官方已吸收的后缀，不改变 unsafe 不变量；这只是范围评估而非安全报告或证明。仍需独立审查及集成复验，作者自测不关闭 Gap，也不证明全面兼容。
