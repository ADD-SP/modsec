# Direct named RESOURCE match identity

## Scope

For successful direct named matches only, `MATCHED_VAR_NAME` includes the current ordinary in-memory RESOURCE binding: `RESOURCE:<label>::::<member>`. `MATCHED_VAR` remains the selected member value. This does not alter the collection key, lookup, update behavior, action/message association, or other variable scopes. The rule-data regression checks both macros in retained `logdata`, TX copies, and later readbacks. It covers two local members, a changed label, missing/nonmatching members, and an unbound fresh transaction.

## Paired evidence

The participating designer's public-API comparison used installed unmodified ModSecurity v3.0.17 and the Rust engine, with identical retained rule files and ordered synthetic inputs. On the common base `a85210313d11e716aa7dacc4864204c645cd2d40`, native logged `RESOURCE:apple::::seed|lychee` and Rust logged `RESOURCE:seed|lychee`; the same discrepancy occurred for a second member and changed labels. At author checkpoint `0b4cd0ac62851e047ceb791ee78d1196b7de0495`, the designer's AFTER run reports all 134 ordered messages equal to native, versus 64 differing message records before. Native empty/unbound scope was `RESOURCE:::::seed|lychee`; fresh unbound transactions were checked separately. These are bounded observations, not claims about internal identities or general RESOURCE semantics.

Raw sources, six physical rule files, input cases, both endpoint observations, versions, commands, and normalized reports are retained under `verification/gaps/T-2351-resource-match-identity/` and in artifact `f38b28a9-512f-491f-9a96-7cd3ad7057b9` (SHA-256 `3c37858749eda57c9abf8b24fb57878a67dc2caf6ddc8cabdd6a66989e92c355`). The report identifies endpoint provenance and limitations; BEFORE states historical inode continuity is absent. Missing-key `setrsc` acceptance differs and is explicitly excluded. No historical exact fenced counterexample was provided by the cited public discussion; the comparison is a newly bounded synthetic case, not a reproduction claim.

## 中文

### 范围

仅对成功的直接命名 RESOURCE 匹配，`MATCHED_VAR_NAME` 包含当前普通内存 RESOURCE 绑定：`RESOURCE:<label>::::<member>`。`MATCHED_VAR` 仍为所选成员的值。此修复不改变集合键、查找、更新行为、动作/消息关联或其他变量范围。规则数据回归检查保留的 `logdata`、TX 副本及后续读取中的两个宏，覆盖两个本地成员、绑定标签变更、缺失/不匹配成员及未绑定的新事务。

### 对照证据

参与设计的成员使用相同保留规则文件和有序合成输入，对照未修改的 ModSecurity v3.0.17 与 Rust 引擎。在共同基线 `a85210313d11e716aa7dacc4864204c645cd2d40` 上，原生结果为 `RESOURCE:apple::::seed|lychee`，Rust 为 `RESOURCE:seed|lychee`；第二个成员和变更标签亦出现同类差异。在作者检查点 `0b4cd0ac62851e047ceb791ee78d1196b7de0495`，设计成员报告 134 条有序消息全部与原生一致，而修复前有 64 条消息记录不同。未绑定范围、空标签及新事务另有实测。结论仅限这些观察，不推断内部身份或一般 RESOURCE 语义。

原始源码、六个物理规则文件、输入、两端观测、版本、命令及规范化报告保存在 `verification/gaps/T-2351-resource-match-identity/` 及制品 `f38b28a9-512f-491f-9a96-7cd3ad7057b9`（SHA-256 `3c37858749eda57c9abf8b24fb57878a67dc2caf6ddc8cabdd6a66989e92c355`）。报告注明各端版本来源和局限；修复前报告说明无法证明历史 inode 连续性。缺失键的 `setrsc` 接受行为不同，明确排除。引用的公开讨论未提供历史精确 fenced 反例；本对照是新建的有限合成用例，不声称复现历史反例。
