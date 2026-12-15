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

## Ordinary assignment RHS missing-selector matrix (T-1138)

The previously reported missing-selector failure was confined to a computed destination (`TX.%{TX.absent}_x=value`); do not conflate it with RHS expansion. For ordinary rule-language RHS expansion, native v3.0.17 replaces each absent TX macro with empty bytes and continues surrounding literal bytes. The new reduced Rust regression assigns `left%{TX.absent}middle%{TX.absent}right` to a literal TX key, verifies `leftmiddleright` through a later denying TX selector and public `tx_get`, and covers a present `fruit` selector (`leftfruitright`) and an empty-only result. The test repeats in fresh transactions. The native provenance is the unchanged local v3.0.17 evidence retained in artifact `60cbe95e-e66d-40bf-975b-2d6280841092` and independently rerun in `5f0da098-92e4-4156-b140-9bf3cc6dbca5`; these runs exercised the missing selector in a destination, not this newly scoped RHS matrix. This RHS behavior change is grounded in the native macro formatter's missing-TX empty projection, and this entry does not claim a new native-run result for the RHS matrix.

Original mixed RHS: `setvar:TX.result=left%{TX.absent}middle%{TX.absent}right`; expected assignment continues and later readback is `leftmiddleright`.
Reduced distinguishing RHS: `setvar:TX.result=left%{TX.absent}right`; expected readback is `leftright` (old Rust returned a missing-variable execution error). Controls: present macro yields `leftfruitright`; macro-only missing RHS stores empty bytes. The computed destination control remains distinct and retains its existing mismatch/error behavior. Reproduce Rust with `cargo test -p modsec --locked --test setvar_destination_macro`.

## 普通赋值 RHS 缺失选择器矩阵（T-1138）

此前记录的缺失选择器失败仅限计算型目标（`TX.%{TX.absent}_x=value`），不得与 RHS 展开混为一谈。对于普通规则语言 RHS，原版 v3.0.17 将每个缺失的 TX 宏替换为空字节，并保留其周围字面量。新增的 Rust 缩减回归将 `left%{TX.absent}middle%{TX.absent}right` 赋给字面 TX 键，通过后续拒绝规则和公开 `tx_get` 验证得到 `leftmiddleright`，并覆盖存在的 `fruit` 选择器（`leftfruitright`）及仅含宏的空结果。测试在新事务中重复。原版来源是未修改本地 v3.0.17 的既有证据 artifact `60cbe95e-e66d-40bf-975b-2d6280841092`，并由 `5f0da098-92e4-4156-b140-9bf3cc6dbca5` 独立重跑；这些执行验证了目标中的缺失选择器，而非本次新增的 RHS 矩阵。此处 RHS 行为修复依据原版宏格式化器对缺失 TX 的空值投影；本条不声称新增 RHS 原版实测结果。

原始混合 RHS：`setvar:TX.result=left%{TX.absent}middle%{TX.absent}right`；预期赋值继续，后续读回 `leftmiddleright`。缩减区分 RHS：`setvar:TX.result=left%{TX.absent}right`；预期读回 `leftright`（旧 Rust 返回缺失变量执行错误）。控制项：存在宏得到 `leftfruitright`；仅缺失宏的 RHS 保存空字节。计算型目标控制仍单独处理，并保留既有差异/错误行为。Rust 复现命令：`cargo test -p modsec --locked --test setvar_destination_macro`。
