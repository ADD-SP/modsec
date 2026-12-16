# T-1521 native participating-design measurements / 原版参与设计实测

## Identity and scope / 身份与范围
Participating Designer agent-3638, 2026-12-16 UTC. Native-only measurement, NOT independent verification, Rust comparison, approval, or acceptance. No repository files edited. Installed public unmodified ModSecurity v3.0.17 is verification-only; no instrumentation, interventions, network traffic, body, response, unkeyed NAMES, or policy/security testing. All labels are synthetic fruit. Public motivation: ADD-SP/modsec #793 comment 7757600160 (624ed8eee1e586a568991ef8f2a1842905179c00 and prior 25e2f2b0ef857e28a8489dc04b88adb238eb9460). This report does not claim to execute either Rust revision or the moving workspace head.

参与设计者 agent-3638，仅实测原版，不是独立复验、Rust 对照、批准或验收。未修改仓库、未插桩，无干预、网络流量、正文、响应、未限定 NAMES 或安全策略测试。输入全部为合成果实标签。动机来自上述公开评论；没有执行或声称覆盖其中的 Rust 提交。

## Reproduce / 复现
Extract this bundle in scratch, then run `bash T1521-native/reproduce.sh`. Requires installed `/usr/local` ModSecurity 3.0.17 and pkg-config, g++ and Python 3. Exact compilation: `g++ -std=c++17 -Wall -Wextra native.cpp $(pkg-config --cflags --libs modsecurity) -o native`. Each run: `./native none.conf inputs.tsv` or `./native lowercase.conf inputs.tsv`; minimal: `./native minimal.conf minimal-inputs.tsv`. stdout and stderr are both retained separately. `check.py` asserts the measured expected observations rather than comparing engines. `generate.py` preserves generation of the main configs and exact TSV inputs; configs themselves are authoritative shared physical files. TSV is case name followed by alternating name/value fields, preserving final empty fields. No header splitting/coalescing.

The exact public C++ client is native.cpp and compiled native executable is included. It loads one config once via RulesSet::loadFromUri; fresh Transaction per row in listed order; processConnection("127.0.0.1",12345,"127.0.0.1",8080), processURI("/pear-crate","GET","1.1") **URI before method**, then addRequestHeader(name,value) in field order, processRequestHeaders only. It reads public retained tx.m_rulesMessages (rule ID, m_message, m_data). No log callback is installed: native default server-log stderr is retained, with non-deterministic IDs unnormalized. No intervention API called. All conn/URI/header returns were 1, config loads 15/15 and minimal 3. Version was runtime ModSecurity v3.0.17 (Linux), pkg-config 3.0.17. Never infer rule matches from phase integers alone.

解包到临时目录运行 `bash T1521-native/reproduce.sh`。规则、输入、C++ 源码及可执行程序均保留。每个配置只加载一次，按 TSV 顺序为每行新建事务。URI 调用参数依次是路径、GET、1.1；随后按输入顺序添加请求头，只运行请求头阶段。通过公开保留消息读取规则编号、消息和数据。没有调用干预接口。阶段返回均为 1，但匹配结论取自消息，不由阶段整数推断。原始 stderr 包含未规范化随机事务标识。

## Actual outcomes / 实际结果
Each full config: 10 transactions, **114 retained messages**; GET positive and completion in all 10, POST negative absent. Both lowercase and uppercase selector spellings select the same case-insensitive set with original key spelling retained. `t:none,t:lowercase` lowercases values but not retained names. Full observed reverse action sequence is exposed by increment plus append actions in 71120/71220; direct log is retained only once per rule, so its multiplicity is NOT an action-count oracle.

| Input row | Input values in add order | Direct and final TX value (none) | Action count | Trace values in measured append order |
|---|---|---|---|---|
| two | Quince, Plum | Quince | 2 | Plum, Quince |
| two_reverse | Plum, Quince | Plum | 2 | Quince, Plum |
| three | Quince, Plum, Guava | Quince | 3 | Guava, Plum, Quince |
| three_reverse | Guava, Plum, Quince | Guava | 3 | Quince, Plum, Guava |
| three_mixed | Plum, Guava, Quince | Plum | 3 | Quince, Guava, Plum |
| repeat_same | Quince, Quince, Quince | Quince | 3 | Quince, Quince, Quince |
| single | Guava | Guava | 1 | Guava |
| miss | unrelated Papaya | absent | 0 | Begin only |
| fresh | Lychee | Lychee | 1 | Lychee |
| empty | empty string | empty string | 1 | one retained key with empty value |

With lowercase, all corresponding fruit values in direct log, TX value and trace are lowercase; counts and original names are unchanged. For two/none, 71124 is exactly `n=TX:fruittrace;v=Begin|REQUEST_HEADERS:x-PEAR-basket:Plum|REQUEST_HEADERS:X-Pear-Basket:Quince`; 71123 is `n=TX:fruithits;v=2`. Three/none similarly records Guava then Plum then Quince. Identical repeated input establishes multiplicity even when final value alone could hide it. Miss has no direct/name/value reader, but hits=0 and trace=Begin; fresh proves no TX carryover through reused rules. Empty value matches @rx ^ and its TX value reader is retained.

每个完整配置实测 10 个事务、114 条保留消息，所有 GET 正控和完成消息出现，POST 负控均未出现。两个大小写不同的限定键查找结果相同，保留原始键名。计数加一与追加轨迹证明：重复候选每项动作均执行，但实测顺序与添加顺序相反，最终直接消息和 TX 值为首个添加值。不能把单条直接消息误判为只执行一次动作。三项、倒序、混合顺序和同值三次均已实测。lowercase 只改变值，不改变保留键名和计数。miss 的计数为 0、轨迹只有 Begin；fresh 未泄漏前一事务 TX；空值能匹配并保留空 TX 值。

## Original/minimal relation and limits / 原例关系与限制
minimal.conf and minimal-inputs.tsv reduce the public observation's keyed request VALUE pattern to three rules and the original published two fruit inputs (X-Pear-Basket=Quince then x-PEAR-basket=Plum). Native direct 71120 and readers 71121/2 all retain first spelling/value. The original public 33-rule fixture was NOT recovered: the public cited artifact 4be97afb-b43e-47d1-8632-f82e0c35283b returned `artifact unavailable` via authorized download. Thus these NEW configs reproduce the public phenomenon's native side, not a claim of byte-identical original-fixture recovery. Author must retain original public evidence plus paired Rust pre/post runs and permanent regressions. Early exact shared fixtures were sent directly to author in artifact da8c025c-f148-4f38-9b3b-30645548f211.

No claim about unrelated-key iteration, unkeyed collections, response headers, chains, captures, observer callbacks, other transforms, exclusion/negation/count selectors, cross-phase effects, persistent storage, audit output, full official/CRS suites, random coverage or Rust correctness. Rule IDs deliberately mirror the public observation but native behavior is ordinary generic SecLang, not ID-specific.

最小文件仅三条规则、公开原例的两项果实输入，原版直接消息和 TX 读者均保留首项。原 33 条规则的公开归档在授权下载时不可用，因此未声称恢复原始文件字节；这些新文件仅复现公开现象的原版一侧。作者负责原例留档、Rust 修复前后对照与永久回归。结论不外推到其他键的全局遍历顺序、未限定集合、响应、链、观察者、其他转换或完整兼容性。

## Environment, provenance and checks / 环境、来源与检查
Native compile and execution separately succeeded; check.py passed exact data assertions for both full configs (checks.log). No Cargo build/test/Clippy/format/Miri/coverage was run or claimed; no dependencies changed. Source archive SHA-256 matches mission appendix A: f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50. environment.txt records compiler, OS, pkg-config, runtime dependencies and installed library hash; native-options.txt records configured optional macros. Source/license/advisory metadata was inspected read-only from local upstream LICENSE (Apache-2.0), SECURITY.md and published CHANGES identifiers, preserved in source-license-advisory-metadata.txt. This is not a complete contemporary advisory inventory or security test. No audit/deny prerequisite or dependency admission claim. No native source or library modified.

Initial compile used pointer access for value-held RuleMessage and failed; corrected to public member dot access before final measurements. Initial trace used a second '=' and native parser rejected it; changed to ':' separator, then both configs loaded and all final measurements/checks succeeded. Rejected intermediate inputs/results are not evidence; exact successful configs and raw outcomes are bundled. Build log is final successful compiler output (empty). Raw-output and fixture hashes identify final bytes.

原版编译、执行和精确数据断言分别成功；没有运行或声称任何 Cargo 检查。归档哈希与任务书一致，库路径及哈希、可选构建组件和上游许可证/公告元数据均留档。无依赖变更、无准入或完整公告清单声明。初始客户端误用指针成员访问、初始轨迹分隔符导致配置拒绝，均修正后重新编译、加载和测量；仅最终成功文件作为证据。
