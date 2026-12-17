# Ordinary RULE metadata expansion / 普通 RULE 元数据展开

## English

Scope: unmodified installed ModSecurity **3.0.17**, public APIs only, offline
synthetic garden pass/log SecRules. Assigned baseline:
`909f30d3b541e0ade1c6ac41c38f527e7cbb3146`. Existing ordinary metadata
implementation, RULE-REV-SETVAR-001, T908, and COMPILED-RULE-METADATA-001 were
checked before editing; their historical receipts are not rerun or claimed as
current results. No archived captures, official cases or broad tests were used.

Seven accepted complete configurations cover explicit/absent metadata, inherited
severity, severity zero, named DEBUG, numeric seven, and literal controls.
Each ruleset is loaded once and used for fresh GET/POST/GET transactions.
The 42-reference matrix is member-major: id, rev, severity, accuracy, maturity,
ver, version; each uses RULE:member, RULE.member, rule:member, rule.member,
Rule:member, RULE:MEMBER. Labels contain no RULE:msg or RULE:logdata references,
so no self-reference is involved. An invalid severity configuration is rejected.

Observed public behavior:
- Ordinary setvar expands lowercase id/rev/severity members with either delimiter
  and case-insensitive family. Uppercase members expand empty. Revision retains
  leading zeros. Severity uses its numeric value (NOTICE=5, DEBUG=7).
- Absent and phase-default severity expand empty in the RULE dictionary, even
  when the retained record's severity and Rust's effective typed label are 4.
- accuracy/maturity/ver/version references expand empty despite explicit typed
  metadata. A populated internal/declaration field does not imply a public
  dictionary member.
- Retained message/logdata references in this matrix all expand empty. The
  ordinary setvar copy and later rule's TX readback contain the actual ID,
  revision and explicit severity. POST does not match; fresh GET repeats the
  first result without leaked transaction state.
- Literal labels and assignment bytes are unchanged.

Before the fix, the exact explicit config loads but request-header processing
fails with `State(InvalidMacro("RULE:id"))` in retained message expansion
(`explicit.rust-before.out` / `.stderr`). The source also accepted only selected
ID/revision aliases and omitted severity in assignment context. The fix supplies
the declaration's severity as borrowed call-scoped metadata, resolves ordinary
ID/revision/severity by dictionary family/member rules, and recognizes the
measured metadata references as empty during retained message interpolation.
It does not change stored metadata, default sequencing or retained logdata's
already-correct empty dictionary behavior.

Reproduce: `bash verification/rule-metadata-expansion/reproduce.sh`.
The script builds a public C++ client and the Rust public example against the
same checked-in complete configs. It compares output after removing only the
native version banner. Public TX lookup, retained record order/IDs, message,
logdata, severity, method and header completion are retained without
nondeterministic IDs. Raw initial native and final Rust outputs are checked in;
no instrumented source, environment dump or external traffic is involved.
`versions.txt` contains only allowlisted versions and release archive hash.
Native source inspection: `src/variables/rule.h` uses exact lowercase member
names; severity reads `hasSeverity()`, not an inherited default.

Permanent isolated tests are in the existing `message_logging` binary under
`rule_metadata_garden`. Run each named test using `-- --exact`; no whole binary
or module execution is authorized. Exact-head build, individual regression,
§2.1, nightly formatting and all-target Clippy receipts are reported separately
on the PR. Two initial mechanical context-field compile errors were corrected
before successful targeted execution. The first fixture attempt was rejected
because unquoted assignment labels included extra equals/colons; the final
shared configs use ordinary bracket-separated values, without grammar changes.

Limits: bounded ordinary deterministic functional QA, not full compatibility.
No chain, continuation, multiMatch, detector or physical-quote tests. No default
action sequencing changes. No new dependencies or public API. §6.4 review:
no project-authored unsafe/FFI objects are directly or indirectly affected:
only borrowed immutable severity metadata and safe byte interpolation change;
no ownership, synchronization, native backend contracts or invariants change.
This is not a safety proof. Gap records remain open for independent integrated
confirmation.

## 中文

范围仅为未经修改的本地 ModSecurity **3.0.17** 公开 API 与离线合成花园
pass/log SecRule。基线为 `909f30d3b541e0ade1c6ac41c38f527e7cbb3146`。
编辑前已核查现有实现及相关 Gap；未重复历史存证、未读取归档数据，
未执行官方用例或宽范围测试。

七组成功配置涵盖显式/缺省元数据、继承严重性、零、DEBUG、数字七以及
字面量对照，每组加载一次后创建独立 GET/POST/GET 事务。
矩阵按 id、rev、severity、accuracy、maturity、ver、version 排序，每项使用
RULE:member、RULE.member、rule:member、rule.member、Rule:member、
RULE:MEMBER 六种写法，共 42 个引用；不含自引用 msg/logdata 标签。
非法 severity 配置被拒绝。

实测 setvar 中字典族名不区分大小写、成员名区分大小写，冒号和点号均可用。
id/rev/显式 severity 返回值，rev 保留前导零，NOTICE=5、DEBUG=7。
继承的默认严重性虽然在日志和 Rust 有效强类型标签中为 4，但 RULE 字典展开
为空；accuracy/maturity/ver/version 即使声明了也为空。矩阵内保留的消息和
logdata 引用全部为空；后续 TX 读回保持赋值结果。POST 不匹配，后一个 GET
结果与第一个相同，无事务泄漏。字面量对照保持不变。

修复前相同显式配置可加载，但消息展开在请求头阶段报
`State(InvalidMacro("RULE:id"))`，已保存输出。修复仅传递调用期借用的显式
severity，按字典族名/成员规则解析普通赋值 id/rev/severity，并在保留消息中
将本次实测的元数据引用展开为空；不修改存储的元数据、已有 logdata 空值
行为、默认动作次序或生成式语法。

复现命令：`bash verification/rule-metadata-expansion/reproduce.sh`。
两端使用相同完整配置，仅删除原版版本横幅后逐字比较公开 TX 查询、
日志顺序/规则 ID、消息、logdata、严重性、方法与阶段完成结果。保存原始输出，
不包含随机事务 ID、环境转储或外部流量。版本及发布包散列见 `versions.txt`。
原版 `src/variables/rule.h` 使用小写精确成员名，severity 查询显式声明状态。

永久测试归入现有 `message_logging` 二进制的 `rule_metadata_garden` 模块，
必须用单个完整测试名和 `-- --exact` 选择，不运行整个二进制或模块。
精确提交的独立构建、定向回归、§2.1、nightly 格式及全目标 Clippy 另记 PR。
初期机械字段编辑导致的两次编译错误已修正；最初带额外等号/冒号的赋值
标签被原版拒绝，最终共享配置改用普通方括号分隔值，未修改语法。

局限：仅有限的普通确定性功能对照，不代表完整兼容性。不涉及链、续行、
multiMatch、检测器、物理引号测试或默认动作次序。无新增依赖或公开 API。
§6.4 直接及间接受影响的项目自写 unsafe/FFI 对象为空：仅借用不可变
severity 与安全字节展开发生变化，所有权、同步、原生后端契约与不变量未变；
这不是安全证明。Gap 等待独立集成复验，仍保持开放。
