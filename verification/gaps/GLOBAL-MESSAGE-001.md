# GLOBAL member macros in retained message and logdata

- Category: semantic difference.
- Status: implemented on this PR; paired native/Rust fixture and permanent regression recorded. Dot-form ordinary member expansion only is claimed; colon-form native acceptance was separately measured but is not claimed as Rust coverage here.
- Scope: `%{GLOBAL.name}` in retained `msg` and `logdata`, bound `global=fruit` collection, absent member, independent direct GLOBAL reader, and TX isolation control. No credentials, other namespaces, expiry, sessions, security scenarios, networking, real data, or arbitrary paths.
- Native evidence: artifact `983079b2-0597-4892-abc5-6228921902b4` (`t1257-native-retained.tar.gz`, SHA-256 `e1b9247722c835541749c9ab6e2a11cf85ba28562cf1d39ba891bd1e59fb646c`), including exact config files, source, executable, raw logs, checker and environment. Native unmodified v3.0.17 accepted both dot/colon fixtures (5 rules); retained `msg` and `logdata` observations for dot: first `/fresh` `G=[] M=[] T=[]`; `/seed` `G=[apple] M=[] T=[peach]`; following `/fresh` `G=[apple] M=[] T=[]`. Direct GLOBAL predicate matched on seed and following fresh; TX predicate matched seed only. A new process/fresh read was empty.
- Paired Rust fixture: `crates/modsec/tests/rule_messages.rs::retained_message_and_logdata_expand_bound_global_members_with_fresh_and_missing_controls` uses the exact dot-form rules and URI order, GET/header-phase transaction calls, and asserts both retained public fields and independent predicate controls. The test passed on the PR source revision; command and later full checks are recorded in the PR.
- Root cause: the initial retained message projection and its post-action re-projection used the generic expander without a GLOBAL binding. Both now use the existing binding and selected key; no storage semantics changed.
- Reproduce native: download the artifact and run `bash t1257-native/reproduce.sh`. Reproduce Rust: `cargo test -p modsec --test rule_messages retained_message_and_logdata_expand_bound_global_members_with_fresh_and_missing_controls --locked`.

## 中文

- 类别：语义差异。
- 状态：本 PR 已实现；记录了 native/Rust 配对夹具和永久回归。仅声明点号形式普通成员展开；native 单独测得冒号形式接受，但此处不声明 Rust 覆盖。
- 范围：保留的 `msg` 和 `logdata` 中 `%{GLOBAL.name}`、绑定的 `global=fruit` 集合、缺失成员、独立 GLOBAL 读取规则和 TX 隔离控制。不涉及凭据、其他命名空间、过期、会话、安全场景、网络、真实数据或任意路径。
- Native 证据：artifact `983079b2-0597-4892-abc5-6228921902b4`（`t1257-native-retained.tar.gz`，SHA-256 `e1b9247722c835541749c9ab6e2a11cf85ba28562cf1d39ba891bd1e59fb646c`），包含原始配置、源码、可执行文件、原始日志、检查器和环境信息。未修改 v3.0.17 接受点号和冒号夹具（各 5 条规则）；点号夹具保留的 `msg` 与 `logdata` 依次观测为：首个 `/fresh` `G=[] M=[] T=[]`；`/seed` `G=[apple] M=[] T=[peach]`；后续 `/fresh` `G=[apple] M=[] T=[]`。独立 GLOBAL 谓词在 seed 和后续 fresh 匹配；TX 谓词仅在 seed 匹配。新进程的 fresh 读取为空。
- 配对 Rust 夹具：`crates/modsec/tests/rule_messages.rs::retained_message_and_logdata_expand_bound_global_members_with_fresh_and_missing_controls` 使用完全相同的点号规则和 URI 顺序、GET/请求头阶段事务调用，并断言两个保留公开字段及独立谓词控制。该测试在 PR 源码版本通过；命令和后续完整检查记录在 PR 中。
- 根因：保留消息的初次投影和动作后重新投影都使用了不含 GLOBAL 绑定的通用展开器。现改为使用已有绑定及所选键；未更改存储语义。
- 重现 native：下载 artifact 后运行 `bash t1257-native/reproduce.sh`。重现 Rust：`cargo test -p modsec --test rule_messages retained_message_and_logdata_expand_bound_global_members_with_fresh_and_missing_controls --locked`。
