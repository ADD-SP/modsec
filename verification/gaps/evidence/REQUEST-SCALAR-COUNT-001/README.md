# PR #992 scalar-count paired measurement / 标量计数前后对照

Participating implementation-team Designer agent-4770. Direct measurement, NOT independent review, verification or merge decision.
实现团队设计成员的直接实测交付，不作为独立审查、独立复验或合并决定。

## Versions / 版本

Before: 9cc7b61a45767303604f19cd6a1a876b8e690129.
After: dad0e03ed7a6593ff8d80a36531713d27fc6dca7 (published #992 head).
Installed unchanged ModSecurity v3.0.17; no upstream build/edit or instrumentation.
Source archive SHA-256 matches Appendix A. Compiler, pkg-config, runtime, Cargo/rustc and allowlisted build settings are in versions.txt, provenance.txt, raw/*.stderr.
Product trees were exported using git archive into disposable /tmp/scalar992/{before,after}, adding only temporary public-client examples. Locked dependencies, ordinary development profile and available caches. Primary repository untouched.

前后版本如上；原版已安装 3.0.17 未修改。主仓库无改动，使用临时源码导出目录；仅临时增加公开 API 示例，按锁文件编译。版本、构建设置及原始输出均保留。

## Public provenance / 公开来源

Read full #980 discussion through next_offset=null first; preserved in PR980-public-discussion.json. Comment 7783135910 is the cited original pre-fix observation, not this agent's prior work. Read #992 review 6382712544 and its actual evidence blocker. Original shared two-line fixture reproduces ID 200199, HEAD /library?edition=4. Additional synthetic fruit/text fixtures and BOTH clients were authored here and compiled from source.

先完整读取 #980 公开讨论；原评论 7783135910 的既有观察有明确归属。本次重新编写并编译两个客户端，复现最小例并增加水果/文本变体，直接补足 #992 审查 6382712544 的前后对照证据。

## Actual results / 实测结果

| Configuration | Before Rust | After Rust | Native before/after | After ordered ID/msg/data |
|---|---|---|---|---|
| Original &REQUEST_METHOD @eq 1 | reject | accept | accept | 6/6 equal |
| REQUEST_METHOD count matrix | reject | accept | accept | 36/36 equal |
| REQUEST_URI count matrix | reject | accept | accept | 36/36 equal |
| REQUEST_URI_RAW count matrix | reject | accept | accept | 36/36 equal |
| QUERY_STRING count matrix | reject | accept | accept | 36/36 equal |
| Ordinary scalar value controls | accept | accept | accept | 72/72 equal; also equal before |
| &REQUEST_PROTOCOL control | reject | reject | accept | separate remaining unimplemented capability; 6 native records |
| Four scalar :pear key forms, dotted QUERY_STRING.pear | reject | reject | reject | rejection category agrees |

Implemented scope: 150 ordered count-fixture records plus 72 ordinary-value records matched exactly, including IDs, labels, data and order. Native before/after stable. Wrong count 0/2 rules stayed silent; count 1 matched in phases 1,2,5. Absent query, explicitly empty query and empty URI all gave scalar cardinality 1 in these measurements. Empty query logdata is an empty string, not omission of the count message. Encoded input distinguishes semantic vs raw URI.

Rulesets reused across six fresh transactions in fixed file order:
1. HEAD /library?edition=4, HTTP/1.1 (actual cited example).
2. OPTIONS /pear, HTTP/1.0 (absent query).
3. GET /pear?, HTTP/1.1 (explicitly empty query).
4. PUT /peach%2Fplum?fruit=pear+plum, HTTP/1.1.
5. GET empty URI, HTTP/1.1.
6. Repeated original HEAD; identical messages to transaction 1.

新增实现范围内，150 条计数夹具消息和 72 条普通值消息的顺序、ID、msg、data 完全一致。原版前后稳定。错误计数 0/2 不匹配；阶段 1、2、5 的计数 1 均匹配。无查询、显式空查询、空 URI 的实测基数均为 1；空 data 不等于无消息。复用规则集，创建独立事务，最后重复原例，未观察到消息泄漏。

Protocol is deliberately a separate remaining unimplemented control, NOT in compatibility totals or an assumption of support. Only explicit 1.0/1.1 tested. Missing/empty version NOT tested, no parity claim.
REQUEST_PROTOCOL 明确作为尚未实现的单独对照项，未计入一致数量；仅测显式版本，不推断缺失或空版本兼容性。

## Public observations / 公开观测

Both clients read identical physical fixtures/manifest.txt, *.rules and cases.tsv, same order, no translation. Final clients configure 127.0.0.1:12345 -> 127.0.0.1:80, no headers/bodies, response 200 / HTTP/1.1.
Rust attaches method/URI/protocol at typed construction; then connection, request headers/body, response headers/body, logging.
C++: connection, processURI(uri, method, version), request headers/body, response headers(200,"HTTP/1.1"), response body, logging.
Public header misnames second argument; retained upstream source excerpt verifies it is method. Ordinary method/URI controls also confirm ordering. Rust has no separate processURI call.

C++ includes modsecurity/rule_message.h and directly traverses tx.m_rulesMessages in retained list order, reading m_rule.m_ruleId, m_message, m_data. Rust traverses tx.messages() in order. These are actual observations, NOT inferred from phase returns. All Rust phase returns Ok(Continue); native URI/phase returns 1, retained separately as API-specific diagnostics.

两个客户端读取完全相同物理文件及顺序，无规则转换。C++ 实际参数为 URI、method、version，已核对原版源码并由普通值消息确认。Rust 在构造时传入输入，无单独 URI 阶段。对照原版保留消息及 Rust 公开消息，不使用阶段整数推断匹配。

## Normalization / 规范化

Raw stdout encodes msg/data bytes as lowercase hex, preserving empty strings, order, transaction index/label. compare.py reversibly decodes to UTF-8 (all data synthetic ASCII) into raw/normalized.json. Compare ordered ID/msg/data and accept/reject categories; error wording need not be identical. Transaction indices never merged. RETURN records retained and checked separately.
Native stderr contains unchanged callback-default messages, nondeterministic unique IDs and paths; retained raw, NOT claimed byte-identical or used as another matching oracle. No full environment, secrets or credentials collected.

输出按字节十六进制编码 msg/data，保留空值、顺序和事务索引；脚本可逆解码，比较消息及加载结果，返回单独检查。原版 stderr 原样保留，含随机 ID，不声称逐字一致；未收集完整环境或机密。

## Reproduce / 复现

From a repository containing both commits:
~~~sh
mkdir -p /tmp/repro992-before /tmp/repro992-after
git archive 9cc7b61a45767303604f19cd6a1a876b8e690129 | tar -x -C /tmp/repro992-before
git archive dad0e03ed7a6593ff8d80a36531713d27fc6dca7 | tar -x -C /tmp/repro992-after
bash /path/to/evidence/reproduce.sh /tmp/repro992-before /tmp/repro992-after
python3 /path/to/evidence/compare.py
~~~
Script compiles C++ via c++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity), Rust via cargo run --locked -p modsec --example scalar992 -- FIXTURES. pkg-config name is modsecurity, NOT libmodsecurity. Native invoked separately for before/after against same unchanged installation/files.

Build/check accounting:
- C++ source build: exit 0, both runs; native-build.stdout/stderr.
- Rust before source build + client: exit 0; raw/before.rust.*.
- Rust after source build + client: exit 0; raw/after.rust.*.
- Native before/after clients: exit 0; raw/{before,after}.native.*.
- Comparator and known-answer assertions: exit 0; raw/comparison.txt.
- No test suites, workspace regressions, Clippy, formatting or safety validation performed by this measurement assignment. No claim of those checks.
- raw/initial retains first exploratory run before explicit Rust connection fields, source attempts/client-initial.rs. It is NOT final evidence of equal connection settings. Final raw/ root files supersede it.
- No binary archived.

构建、执行及对照均成功且分项留档；本次不执行测试套件、Clippy、格式或安全验证。raw/initial 初次运行尚未显式设置 Rust 连接字段，仅作探索记录；最终 raw 根目录采用相同连接设置。归档不含二进制。

## Limits / 边界

Finite participating-team evidence for specified scalar count admission and ordinary-value controls only; not complete compatibility or independent verification. No official suites, security/vulnerability testing, traffic, instrumentation, intervention calls, concurrency, persistence or audit-sink comparison. Author should preserve sources/fixtures/results under §5.5, update evidence scope, and obtain assigned independent review decision. Protocol stays separate. No production edits here.

仅限有限实现团队实测，不代替独立审查，不宣称完整兼容；不涉及正式套件、安全测试、流量、插桩、干预、并发、持久化或审计输出。作者应按 §5.5 保存证据，修订范围并请求指定审查者决定；协议计数仍为单独缺口。
