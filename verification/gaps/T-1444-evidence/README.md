# T-1444 participating-design empirical evidence / 参与设计实测证据

Date: 2026-12-16 UTC. No production edits, instrumentation, network transaction
traffic, or security/vulnerability tests. These are ordinary bounded fruit-label
metadata records. This is participating-design measurement, not independent
review or acceptance.

日期：2026-12-16 UTC。无产品代码修改、插桩、网络事务流量或安全/漏洞测试。
仅使用有界的普通水果标签元数据。本材料为参与设计实测，不是独立审查或验收。

## Revisions and setup / 版本和环境

- Proposed Rust: 64e52267a09898b9e27eb25e35203e98459620f4 (#769).
- Original Rust: a776f0dbabd36e162c5b3cb78607c9c2c2e5321c,
  the actual last integrated parent before the tag implementation commits.
  The assignment's moving-main ad3adb... object is absent locally; it is NOT
  claimed as tested. Original is a separate detached worktree.
- Native: installed /usr/local libmodsecurity v3.0.17, C++17 public API.
  Runtime whoAmI, pkg-config, ldd and exact versions are in environment.txt.
  Tarball hash matches mission; 487 source/header files compare byte-identically
  with the released archive (source-compare.txt). No modifications made.
- Cargo.lock hash, native library hash, components, Apache-2.0 upstream license,
  and advisory-source check are retained in provenance.txt/advisory-check.txt.
  No added/updated dependencies; registry-age admission is not applicable.
  Published advisory metadata checked read-only; not a full security audit.

Rust 提案版本和原始版本如上。原始版本为功能提交前实际已集成父提交；
任务中移动主线 ad3adb... 在本地对象库不存在，未声称测试过它。
原版 C++ 公共接口来自 /usr/local v3.0.17。环境、动态链接、源码一致性、
许可证和公告来源检查均有记录。未新增或升级依赖，未进行漏洞复现。

## Identical inputs / 相同输入

Both clients open ONE PHYSICAL /tmp/t1444-evidence/shared.txt, split at the same
"=== name" delimiters, and pass each following complete section (including final
newline) unchanged to their public rules loader. Both reuse one ruleset per
section and create three fresh transactions in GET, POST, GET order at /fruit.
Native processURI("/fruit", method, "1.1"); native connection is loopback synthetic
metadata only, no socket. Each transaction calls request headers then logging.
Rust Request carries the same method/URI. Native also calls connection/URI setup
as required by that API. Clients print native integer status versus Rust typed
Outcome, not falsely equated representations.

两端读取同一物理文件、相同分段规则字节，每段只加载一次，依次创建 GET、POST、
GET 三个新事务，URI 都是 /fruit。原版额外执行其接口要求的连接和 URI 初始化，
不建立套接字。每个事务均执行请求头和日志阶段。返回值保留原始表示，不强行把
C++ 整数状态与 Rust 枚举等同。

## Results / 结果

All native execution calls returned 1; all proposed-Rust executed phases returned
Ok(Continue). Retained message fields inspected: native public tx.m_rulesMessages,
m_rule.m_ruleId, m_message, m_data, m_tags; Rust messages().

| Case | Native v3.0.17 | Proposed Rust |
|---|---|---|
| ordered | accept; GET tags default-pear, declared-pear, dup, updated-pear, dup, last; data pear | same |
| empty | reject tag:'' | ACCEPT: mismatch |
| missing | accept; unmatched ID has no effect, apple only | same |
| before | accept; update before declaration yields apple, pear | same |
| nolog | accept; zero retained messages even for GET | same |
| direct_control | accept; original msg fruit beats updated msg pear, apple tag unchanged | same |
| missing_operand | reject bare tag | ACCEPT: mismatch |
| empty_actions | reject empty action list | reject |
| fresh_dynamic | accept; declared-GET/updated-GET, then POST/POST, then GET/GET | same |
| empty_missing_target | reject empty tag even for absent rule ID | ACCEPT: mismatch |

ordered: declared action sets TX.fruit from apple to pear on the matching rule.
Inherited, declared AND update tags all expand to pear, as does logdata: expansion
is after that setvar, not frozen on load or before rule execution. Repeated updates
append and preserve duplicates. POST no-match produces no record in the streq
cases; final GET is fresh and repeats the first event, not accumulated tags.

Original Rust rejects all tag-update sections with unsupported rule-update action
tag; only direct_control executes, and empty_actions is rejected. Minimal original
counterexample is minimal.txt, with three-rule-line configuration and one tag
update. Both clients read that same physical file too. Native/proposed produce
one apple tag on GET, none on POST, one apple on fresh GET; original rejects load.

原版和提案版在正常顺序、重复标签、声明前更新、未命中 ID、nolog、跨新事务展开
等范围内一致。原版拒绝空 tag、缺少操作数的 tag，即使目标 ID 不存在；当前提案
错误接受，已反馈作者。ordered 用例中本规则 setvar 将 apple 改为 pear，默认、
显式和更新标签及 logdata 均得到 pear，说明展开晚于该 setvar，而非加载时固定。
原始 Rust 不支持 tag 更新，最小反例及原始输出一并保存。

## Reproduction / 复现命令

From proposed checkout, copy client.rs to crates/modsec/examples/t1444_pair.rs.
Place this bundle at /tmp/t1444-evidence (or substitute absolute path identically
in BOTH invocations). No Cargo offline resolution or test-name filtering.

    g++ -std=c++17 /tmp/t1444-evidence/client.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1444-evidence/native
    /tmp/t1444-evidence/native /tmp/t1444-evidence/shared.txt > native.out 2> native.err
    cargo run --locked -p modsec --example t1444_pair -- /tmp/t1444-evidence/shared.txt > rust.out 2> rust-build.txt
    git worktree add --detach /tmp/t1444-original a776f0dbabd36e162c5b3cb78607c9c2c2e5321c
    cp /tmp/t1444-evidence/client.rs /tmp/t1444-original/crates/modsec/examples/t1444_pair.rs
    cd /tmp/t1444-original
    CARGO_TARGET_DIR=/workspace/target cargo run --locked -p modsec --example t1444_pair -- /tmp/t1444-evidence/shared.txt > original-rust.out 2> original-rust-build.txt

Repeat native and proposed/original Cargo commands replacing shared.txt with
minimal.txt for minimal-*.out. All final commands exit 0 (load rejections are
printed data, not process errors). Initial C++ compilation used arrow rather
than dot on retained RuleMessage values and failed; corrected source compiles
and actual final measurements above use the corrected client. No engine change.

复现时将 client.rs 放入临时 example 路径；两端必须使用同一个绝对夹具路径。
所有最终命令退出 0，加载拒绝作为观测数据打印。初次 C++ 客户端误用箭头访问
值对象，修正为点号后重新编译执行；不是引擎修改。

## Superseding paired run at corrected head / 修复后版本的补充对照

The earlier proposed-Rust output above is intentionally retained as historical
evidence from `64e52267`. After the empty-operand fix at `bd734085` (current
tested source HEAD `f973efb2aaa98a6e48d964cd00a9895899739c35`), BOTH retained
public-API clients were rerun against the same physical `shared.txt`. Raw
results are `corrected-native.out/.err` and `corrected-rust.out`;
`corrected-rust-build.txt` records the Rust invocation/build, and
`corrected-commands.txt` records commands. Native remains unmodified installed
v3.0.17. Both reject empty `tag:''`, bare `tag`, and empty tag even when the
target ID is absent. Both accept the nonmatching ID case without effect. Native
reports generic parse errors; Rust reports its specific non-empty-tag error;
error wording is not claimed identical. Other measured cases were repeated in
this paired run. The comparison is limited to this fixture and these public API
observations.

修复前 `64e52267` 的提案版输出作为历史证据保留。空操作数修复提交
`bd734085` 后，在当前测试源码 HEAD `f973efb2aaa98a6e48d964cd00a9895899739c35`
上，重新运行了双方保留的公共 API 客户端，使用同一物理 `shared.txt`。
原始结果为 `corrected-native.out/.err` 和 `corrected-rust.out`；
`corrected-rust-build.txt` 保存 Rust 命令/构建输出，`corrected-commands.txt`
保存命令。原版仍是未经修改的已安装 v3.0.17。双方均拒绝空 `tag:''`、无操作数
`tag`，以及目标 ID 不存在时的空标签；双方接受未匹配 ID 且无效果。原版给出通用
语法错误，Rust 给出非空标签错误；不声称错误文本相同。补充对照也重跑其他测量项。
结论仅限该夹具及这些公共 API 观测。

## Scope and limitations / 范围与局限

This measures loading, retained ordinary rule-message metadata, order, method
match/no-match and fresh transactions only. It does not validate audit/error log
sinks, concurrency, unrelated rule management, severity/transformation behavior,
all parsing spellings, or any security behavior. stderr is preserved raw and may
contain native nondeterministic transaction IDs; no normalization was applied.
This participating designer did not perform production edits, Git commits, PR
writes or Rust regression checks. Follow-up author changes, permanent tests,
bilingual report, and the current check record are in the repository and PR;
this archive intentionally preserves the measurements as originally taken.

仅覆盖加载、普通保留消息及其顺序、新事务与匹配/未匹配；不覆盖日志接收端、
并发、其他规则管理或安全行为。stderr 原样保留，可能包含非确定事务 ID；
没有规范化。本实验人未修改引擎、提交代码、写入 PR 或运行 Rust 回归检查。
后续作者修改、永久测试及当前检查记录在仓库与 PR 中；本归档保留实测时的原始记录。
