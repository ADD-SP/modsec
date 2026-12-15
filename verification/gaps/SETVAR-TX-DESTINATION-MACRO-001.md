# SETVAR-TX-DESTINATION-MACRO-001: computed ordinary TX destination

- **Category:** semantic difference / compatibility feature
- **Status:** partial; the delivered behavior is limited to ordinary computed TX assignments whose referenced TX selector exists. Other destination forms below are explicitly excluded from the compatibility claim and remain open gaps.
- **Discovered on:** `4a1ce15d138e4a6105be847f7b62d4b618718a69`.
- **Scope:** ordinary transaction-local `setvar:TX.<destination>=<value>` where destination contains a TX macro that resolves at execution. Unknown namespaces, missing selectors, computed unset, chains, other namespaces, recursive expansion, persistence, or custom behavior are not covered by the delivered compatibility claim.

## Probe and current evidence

Synthetic rule words only. Rust public `Engine::load`, transaction creation, phase execution and `tx_get` are exercised in `crates/modsec/tests/setvar_destination_macro.rs`:

- populate `TX.kind=fruit`, assign `TX.%{TX.kind}_apple=ripe`, and verify the later selector `TX:fruit_apple` denies and reads back `ripe`;
- run twice with the same immutable ruleset and verify each fresh transaction's result;
- preserve literal destination behavior;
- changing `TX.kind` from `fruit` to `pear` before a second computed assignment writes `TX:pear_apple=plum` while preserving `TX:fruit_apple=ripe`; each of two fresh transactions independently repeats the writes;
- literal `!TX.apple` deletes the key. Rust's literal, unknown-macro and computed-unset observations are also covered.
- public `tx_get` readback observes literal assignment bytes, both computed destinations after the label changes, and `None` after deletion; a separate fresh transaction also begins without the deleted key. A later literal `TX:apple` selector following deletion does not deny. These are ordinary transaction-local observations, not native value-getter equivalence.

Reproduce: `cargo test -p modsec --locked --test setvar_destination_macro`.

## Outstanding matrix

Native v3.0.17 public API observations (Designer agent-1954; synthetic `apple`, `pear`, `peach`, `plum` values): `setvar:'tx.%{tx.label}=peach'` after setting label `apple` writes `TX:apple=peach`; changing label to `pear` and assigning `plum` writes `TX:pear=plum`, leaving apple unchanged. Later literal selectors read the values. Repeating the rules in two transactions confirms reset/isolation. Literal `!tx.apple` loads and removes the value. Computed unset (`!tx.%{tx.label}`), with or without `=`, rejects at load; unknown `%{FRUIT:pear}` rejects at load; missing `%{tx.label}` is accepted and writes an empty TX key, observed through whole-TX `MATCHED_VAR_NAME=TX:` and value `peach`.

Rust agrees on concrete computed assignment, repeated destination change, later readback, reset, and literal deletion. Rust's public regression explicitly asserts acceptance at load for both `TX.%{FRUIT:pear}=peach` and `!TX.%{TX.kind}`. **Known mismatches:** native `unknown.conf` rejects the unknown namespace macro at load with `Expecting a variable`; Rust accepts it. Native rejects computed unset `!tx.%{tx.label}` at load with `Expecting an action` (and the form with `=` with `unexpected SETVAR_OPERATION_EQUALS`); Rust accepts the no-equals form. Rust fails on a missing TX macro at execution whereas native accepts and writes the empty TX key. These remain unresolved compatibility gaps; no claim of full parity. The exact native load outcomes and configs are retained in public evidence artifact `60cbe95e-e66d-40bf-975b-2d6280841092` (`outcomes.txt`, `unknown.conf`, `unset-no-equals.conf`, `lifecycle.conf`); reproduce using the artifact's `reproduce.sh` as described above. Reproduce Rust: `cargo test -p modsec --locked --test setvar_destination_macro`. Native public evidence artifact `60cbe95e-e66d-40bf-975b-2d6280841092` (`T826-native-fruit-evidence.tar.gz`, SHA-256 `ffaa54c8f2a7945ad8b1e7181b842bb580fb6d148e1b52634319b343cfe1cabf`) retains executable C++ client, fixtures, exact command/environment and raw output; extract in `/tmp` and run `bash /tmp/fruit-evidence/reproduce.sh`. It uses unchanged local v3.0.17, official source hash verified, without instrumentation/network. Earlier failed C++ build omitted `modsecurity::` namespaces and is not evidence.

Independent native rerun (agent-1936, current assignment): extracted the retained fixture archive in a clean scratch container, verified `pkg-config` reports ModSecurity `3.0.17`, and ran its `reproduce.sh` followed by `cat outcomes.txt`. It reconfirmed the changed-label assignments and literal deletion/reset observations above; unsupported unknown-namespace and computed-unset forms reject at load, while missing-selector and no-equals computed-unset controls match the distinctions above. Run summary: artifact `5f0da098-92e4-4156-b140-9bf3cc6dbca5`; source archive SHA-256 `ffaa54c8f2a7945ad8b1e7181b842bb580fb6d148e1b52634319b343cfe1cabf`. No instrumentation, network, or non-synthetic inputs were used. This is corroboration of the existing matrix, not a new compatibility claim.

# T-1147: Missing TX component with fixed suffix

The earlier native measurements in this record establish that an absent TX selector substitutes the empty byte string in a computed assignment destination and that an empty resulting component can be stored. This increment narrows the implementation correction to the discriminator where a fixed nonempty `_x` suffix remains. The Rust regression in `crates/modsec/tests/setvar_destination_macro.rs` retains prior present-macro, literal, non-TX and unknown-macro controls and adds repeated missing-selector assignment to `TX.%{TX.absent}_x`; readback discriminates suffix preservation from the prior runtime error.

The retained public native evidence did **not** execute this exact `_x` input, so native behavior for the minimized string is a verification omission, not an independently measured result. Empty-component admission is unchanged. Strict public macro expansion, other namespaces, computed unset, and RHS behavior are out of scope; #627 separately owns RHS policy.

### 中文

本记录前述原生测量表明，计算赋值目标中的缺失 TX 选择器会替换为空字节串，且空结果组件可以存储。本次增量将实现修正限定于仍带固定非空 `_x` 后缀的区分用例。Rust 回归 `crates/modsec/tests/setvar_destination_macro.rs` 保留已有的存在宏、字面目标、非 TX 和未知宏控制，并增加对 `TX.%{TX.absent}_x` 的重复缺失选择器赋值；读回结果可区分后缀保留与先前运行时错误。

现有公开原生证据**未运行**完全相同的 `_x` 输入，因此该最小字符串的原生行为属于验证遗漏，而非独立测量结论。空组件准入行为保持不变。公开严格宏展开、其他命名空间、计算删除及 RHS 行为均不在范围内；#627 单独负责 RHS 策略。

## T-1147 fixed-suffix native confirmation

- **Baseline:** `650037b120da1bb49af10a36273e48e6e50a1c59` before the T-1147 destination fix (`4a1ce15d138e4a6105be847f7b62d4b618718a69` is the original feature baseline recorded above). The retained Rust regression's prior assertion observed a transaction error for this destination.
- **Native:** unmodified installed ModSecurity 3.0.17 (`pkg-config --modversion modsecurity` = `3.0.17`) in the assigned isolated container. Exact fixture and public-API C++ probe are in `native-fixed-suffix/`. Command: `sh verification/gaps/SETVAR-TX-DESTINATION-MACRO-001/native-fixed-suffix/run.sh` (or invoke the same relative path from the fixture directory). Output: `load=3 error=` and `phase=1 intervention=1 status=403`. The intervention is the later `TX:_x` equals `again` label after two assignments to `TX.%{TX.absent}_x`; this confirms empty missing component plus retained `_x` suffix and last-write readback. No instrumentation/network.
- **Rust:** `cargo test -p modsec --locked --test setvar_destination_macro`; regression exercises two writes and `tx_get("_x") == Some(b"again")` plus prior positive/literal/unknown controls.
- Empty-result component admission remains outside this fix and its prior native control remains the evidence for that behavior. Present-component and fresh-transaction controls remain in the existing Rust test and earlier native evidence. The native new fixture isolates this increment's exact missing-plus-fixed-suffix discriminator rather than asserting unrelated semantics.
- **Scope boundary / linkage:** this corrects only ordinary computed TX destination expansion. It does not change assignment RHS expansion (tracked separately by #627 / T-1138), public strict expansion APIs, empty-key admission, or namespaces. The #627 work shares `state.rs` assignment-expansion code; author coordination requested directly, and integration must preserve both the destination-only fallback and RHS policy change.

### 中文：T-1147 固定后缀原生确认

- **基线：** T-1147 目标修复前的 `650037b120da1bb49af10a36273e48e6e50a1c59`；原始功能基线 `4a1ce15d138e4a6105be847f7b62d4b618718a69` 已在上文记录。现有 Rust 回归的修复前断言观察到该目标在事务执行时报错。
- **原生：** 指定隔离容器中未修改的已安装 ModSecurity 3.0.17（`pkg-config --modversion modsecurity` 返回 `3.0.17`）。精确夹具和公开 API C++ 探针见 `native-fixed-suffix/`。命令：`sh verification/gaps/SETVAR-TX-DESTINATION-MACRO-001/native-fixed-suffix/run.sh`（也可在夹具目录执行相同相对路径）。输出为 `load=3 error=` 和 `phase=1 intervention=1 status=403`。干预来自两次写入 `TX.%{TX.absent}_x` 后对 `TX:_x` 的后续 `again` 匹配，证实缺失部分为空且 `_x` 后缀保留，并能读回最后写入值。无插桩、无网络。
- **Rust：** `cargo test -p modsec --locked --test setvar_destination_macro`；回归检查两次写入、`tx_get("_x") == Some(b"again")`，以及既有存在成员、字面目标和未知宏控制。
- 空结果组件准入不属于本修复，其先前原生控制仍是该行为的证据。存在成员和新事务控制仍由既有 Rust 测试及较早原生证据覆盖。新增原生夹具仅隔离本次“缺失成员 + 固定后缀”区分用例，不扩大无关语义主张。
- **范围边界／关联：** 本修复仅针对普通计算 TX 目标展开，不改变赋值 RHS 展开（由 #627 / T-1138 单独跟踪）、公开严格展开 API、空键准入或命名空间。#627 同样涉及 `state.rs` 赋值展开代码；已直接请求作者协调，集成时须同时保留目标端专用缺失值回退和 RHS 策略变更。



## Ordinary assignment RHS missing-selector matrix (T-1138)

The previously reported missing-selector failure was confined to a computed destination (`TX.%{TX.absent}_x=value`); do not conflate it with RHS expansion. For ordinary rule-language RHS expansion, native v3.0.17 replaces each absent TX macro with empty bytes and continues surrounding literal bytes. The new reduced Rust regression assigns `left%{TX.absent}middle%{TX.absent}right` to a literal TX key, verifies `leftmiddleright` through a later denying TX selector and public `tx_get`, and covers a present `fruit` selector (`leftfruitright`) and an empty-only result. The test repeats in fresh transactions. Native RHS measurement is separately retained in Designer agent-2752’s artifact `28439c38-bd4c-437a-9727-4e521cd5bbb5` (`T1138-native-fruit-evidence.tar.gz`, SHA-256 `5490c1fab498ae3fd2cc71192221b1d2a984e2b34b7f15377a2a58ca6b851853`). Its preserved C++ client invokes the public v3.0.17 API on synthetic local `GET /fruit`, loads each ruleset once, runs two fresh transactions, then reads retained `m_rulesMessages` (rule ID, message and data). `reproduce.sh` builds with `g++ -std=c++17 -Wall -Wextra ... $(pkg-config --cflags --libs modsecurity)` and runs every fixture; REPORT.md, source, raw outputs and environment/provenance are retained in the archive. Runtime and pkg-config identify 3.0.17. The source archive SHA-256 is `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`; comparison found no source-content changes, only generated `.deps/*.Plo` differences. There was no instrumentation or network traffic.

The native original fixture is not textually identical to the Rust regression: with `TX.pear` absent, it assigns `apple%{TX.pear}plum`, then checks a later `TX:apple` equality and retained readback; a later action writes a marker. Both transactions returned URI and headers phase results `1`, and retained the readback, equality and marker messages in order; observed values were `TX:apple=appleplum`, marker `mango`. Present control read `applepeachplum`; repeated-missing control read `appleplummango`; present-empty control (create empty `pear` via `%{TX.peach}` with `peach` absent) read `appleplum` and separately confirmed `&TX:pear=1`, `pear=[]`; literal control read `appleplum`. Direct textual empty assignment was rejected at load and retained as a negative control; final corrected runner completed the main fixtures. The reduced native fixture keeps the same assignment and marker but only unconditional retained readback; both fresh transactions reported `apple=[appleplum];marker=[mango]`. Thus the native evidence observes actual assignment continuity and later retained readback, not only macro formatting. It is Designer evidence, not independent Rust verification.

Scope is fixed nonempty destination `TX.apple`, these ordinary RHS cases, synthetic labels, two transactions and retained-message observation. It does not measure dynamic destinations, recursion, arithmetic, other namespaces, security outcomes, external state or network traffic. Earlier artifacts `60cbe95e-e66d-40bf-975b-2d6280841092` and `5f0da098-92e4-4156-b140-9bf3cc6dbca5` measure destination behavior, not this RHS matrix.

Original mixed RHS: `setvar:TX.result=left%{TX.absent}middle%{TX.absent}right`; expected assignment continues and later readback is `leftmiddleright`.
Reduced distinguishing RHS: `setvar:TX.result=left%{TX.absent}right`; expected readback is `leftright` (old Rust returned a missing-variable execution error). Controls: present macro yields `leftfruitright`; macro-only missing RHS stores empty bytes. The computed destination control remains distinct and retains its existing mismatch/error behavior. Reproduce Rust with `cargo test -p modsec --locked --test setvar_destination_macro`.

## 普通赋值 RHS 缺失选择器矩阵（T-1138）

此前记录的缺失选择器失败仅限计算型目标（`TX.%{TX.absent}_x=value`），不得与 RHS 展开混为一谈。对于普通规则语言 RHS，原版 v3.0.17 将每个缺失的 TX 宏替换为空字节，并保留其周围字面量。新增的 Rust 缩减回归将 `left%{TX.absent}middle%{TX.absent}right` 赋给字面 TX 键；后续拒绝规则及公开 `tx_get` 均观察到 `leftmiddleright`。测试还覆盖存在的 `fruit` 选择器（`leftfruitright`）、重复缺失选择器（`leftmiddleright`）及仅含缺失宏的空结果，并在两个新事务中重复。

原版 RHS 矩阵来自 Designer agent-2752 的 artifact `28439c38-bd4c-437a-9727-4e521cd5bbb5`（`T1138-native-fruit-evidence.tar.gz`，SHA-256 `5490c1fab498ae3fd2cc71192221b1d2a984e2b34b7f15377a2a58ca6b851853`）。其中保存的 C++ 客户端通过原版 v3.0.17 公共 API，对合成的本地 `GET /fruit` 执行每份规则集加载一次、两个独立事务，并读取保留的 `m_rulesMessages`（规则 ID、消息和数据）。`reproduce.sh` 使用 `g++ -std=c++17 -Wall -Wextra ... $(pkg-config --cflags --libs modsecurity)` 构建并运行所有夹具；归档包含 REPORT.md、源码、原始输出和环境/来源信息。运行时及 pkg-config 均标识为 3.0.17。原始源码归档 SHA-256 为 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`；比对未发现源码内容变化，仅生成的 `.deps/*.Plo` 不同。未使用插桩或网络。

原版原始夹具与 Rust 回归并非逐字相同：在 `TX.pear` 缺失时赋值 `apple%{TX.pear}plum`，随后检查 `TX:apple` 相等性及保留读回；后续动作写入标记。两个事务的 URI 和 headers 阶段结果均为 `1`，并按序保留读回、相等性和标记消息；观测值为 `TX:apple=appleplum`，标记为 `mango`。存在值控制读回 `applepeachplum`；重复缺失控制读回 `appleplummango`；存在但为空的控制（通过缺失的 `%{TX.peach}` 创建空 `pear`）读回 `appleplum`，并单独确认 `&TX:pear=1`、`pear=[]`；字面控制读回 `appleplum`。直接文本空赋值在加载时被拒绝并作为负控制保留；最终修正的运行器完成了主要夹具。缩减原版夹具保留相同赋值和标记，但只做无条件保留读回；两个独立事务均报告 `apple=[appleplum];marker=[mango]`。因此原版证据观测的是实际赋值连续性及后续保留读回，而非仅宏格式化。此证据由 Designer 提供，不是独立 Rust 验证。

范围限定为非空字面目标 `TX.apple`、这些普通 RHS 情形、合成标签、两个事务及保留消息观测。不涉及动态目标、递归、算术、其他命名空间、安全结果、外部状态或网络流量。先前 artifact `60cbe95e-e66d-40bf-975b-2d6280841092` 和 `5f0da098-92e4-4156-b140-9bf3cc6dbca5` 测量的是目标行为，并非本 RHS 矩阵。

原始混合 RHS：`setvar:TX.result=left%{TX.absent}middle%{TX.absent}right`；预期赋值继续，后续读回 `leftmiddleright`。缩减区分 RHS：`setvar:TX.result=left%{TX.absent}right`；预期读回 `leftright`（旧 Rust 返回缺失变量执行错误）。控制项：存在宏得到 `leftfruitright`；重复缺失宏仍保留两侧字面量；仅缺失宏的 RHS 保存空字节。计算型目标控制仍独立，保留其既有差异/错误行为。Rust 复现命令：`cargo test -p modsec --locked --test setvar_destination_macro`。

