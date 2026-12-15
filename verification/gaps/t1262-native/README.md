# T-1262 participating design measurement (native only)

## Scope and result
This is author-facing native measurement, NOT independent Rust verification or a merge approval.
No repository edits, security tests, invalid bodies, external traffic, corpus, instrumentation or native source modifications.
All five transactions are public C++ API calls in a scratch container using unchanged local v3.0.17.
Each run creates a fresh ModSecurity, RulesSet and Transaction.
One unchanged rules.conf is reused across every input.

Configuration: SecRuleEngine On; SecRequestBodyAccess On; SecArgumentsLimit 3.
A phase-1 Content-Type equality rule selects JSON only for application/json.
URI /fruit?apple=query, method POST, version 1.1 (processURI argument order is URI, method, version).
That query contributes ONE argument. Input files have NO trailing newline.

| File | Content-Type | Exact body | p1 E/P | p2 E/P | p3 E/P | p2/p3 &ARGS=3 |
|---|---|---|---|---|---|---|
| exact.json | application/json | {"apple":"red","pear":"green"} | empty/empty | 0/0 | 0/0 | yes |
| extra.json | application/json | {"apple":"red","pear":"green","plum":"purple"} | empty/empty | 1/1 | 1/1 | yes |
| plain.txt | text/plain | apple pear | empty/empty | 0/0 | 0/0 | no |
| normal.form | application/x-www-form-urlencoded | apple=red&pear=green | empty/empty | empty/empty | empty/empty | yes |
| extra.form | application/x-www-form-urlencoded | apple=red&pear=green&plum=purple | empty/empty | empty/empty | empty/empty | yes |

E = REQBODY_ERROR, P = REQBODY_PROCESSOR_ERROR.
Both scalar counts are ONE even for empty values: empty does NOT mean absent.
Snapshots use logdata macros; separate @rx ^$ / @streq 0 / @streq 1 predicates discriminate all three values.
Public tx.m_rulesMessages retained messages provide rule id, phase, message and data.
Native load returns 37 (positive rule count); every invoked transaction API returns 1.
All cases report no intervention, non-disruptive, status 200. Phase 3 is response headers;
response body is also called but no phase-4 rules are claimed.

## Reproduce
Use kon-modsec:swarm-v2 (or provided reference environment), unpack this directory anywhere, then:
    cd /tmp/t1262
    ./reproduce.sh

The script builds client.cc with:
    g++ -std=c++17 -Wall -Wextra client.cc $(pkg-config --cflags --libs modsecurity) -o client
One exact individual invocation:
    ./client /tmp/t1262/rules.conf application/json /tmp/t1262/extra.json > extra.json.out 2>extra.json.stderr

Rules are loaded from argv[1], Content-Type comes from argv[2], body bytes from argv[3].
No socket is opened. IP literals passed to processConnection are synthetic metadata, not destinations.
Raw stdout and stderr are retained per input. stdout is deterministic for these markers;
stderr contains original engine diagnostics including nondeterministic transaction IDs, unnormalized.
assert_results.py checks expected phase-correct snapshots and matching/nonmatching predicates.

## Source-driven design guidance
The two native variables resolve separate anchored scalar members (source-excerpts.txt).
transaction.cc:703 writes E alone for request-body-no-files size limit (not exercised here).
transaction.cc:755-763 writes E and P together on JSON parser result.
JSON::addArgument, json.cc:157-159, returns 0 when transaction.addArgument rejects an argument;
transaction.cc:287-291 rejects when current total >= configured argument limit.
Thus one additional *valid* JSON member cancels parsing and sets both status strings to 1.
transaction.cc:801-806 extracts URLencoded arguments but DOES NOT set either status:
normal form retains initial empty strings; do not coerce every false status to literal 0.
transaction.cc:823-824 writes both 0 for UnknownFormat (plain text).
Multipart also has a no-files-size branch that writes E only (read, not exercised).
Distinct variable names are NOT a semantic alias contract.

Recommended implementation: independently stored raw scalar statuses (initial empty),
updated by actual processing outcome paths; boolean host helpers can derive status == "1".
Expose each through generated SecLang parsing/resolution and registered host readbacks as needed.
Do not derive raw status solely from bool, infer error merely from argument truncation for all
processors, or globally initialize both raw variables to 0. Preserve raw status through later phases.
T1256 XML limits, size-limit executions, malformed input, broader processor families and persistent/
cross-transaction state are OUT OF SCOPE. No equality claim for all possible E/P paths.

## Evidence quality and checks
Final native build: PASS; five executions: PASS; assert_results.py: PASS.
Rust build/tests/Clippy/fmt: NOT RUN (native-only assignment; no Rust changes).
Track those separately in the author PR; do not invalidate passed tests when only a later formatting check fails.
No new dependencies or production linkage introduced; this standalone measurement client links libmodsecurity.

Initial adapter failures are retained, NOT treated as engine differences:
- initial-build.log/client-before-build-fix.cc: unqualified ModSecurityIntervention compile failure,
  fixed to modsecurity::ModSecurityIntervention.
- rules-before-config-fix.conf/*.out.initial-load: native rejects ARGS_COUNT macro, replaced with
  &ARGS @eq 3 rules, keeping all failed raw load outcomes.
- *.out.phase-label-before-fix/client-before-phase-fix.cc: initial printing added one incorrectly
  to RuleMessage::getPhase(); final client prints getPhase() unchanged. Explicit message labels
  always encoded intended phases. Discard incorrect printed phase number in preserved initial files.
- rules-before-empty-marker.conf preserves first successful rules before empty-value predicates.

environment.txt records compiler, package/runtime versions, dependencies, environment and library resolution.
source-original-comparison.txt confirms SHA256 equality of each inspected native source file to
original tar members; tar archive SHA256 equals required f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
offline-source-license-advisory.txt records Apache-2.0 license and local upstream changelog security entries.
This was an offline local-source/license/advisory-record check, not an exhaustive current advisory search,
not vulnerability testing and not a claim that the reference software is free of advisories.

## 中文摘要
本材料仅为参与设计的原生实测，不是 Rust 独立复验或合并批准。无仓库修改、插桩、无效请求体、安全测试或网络流量。
同一 rules.conf，参数总量上限 3，URI 查询已占一个参数。普通 JSON 两个成员时两变量为 0；
增加一个合法水果成员时两变量为 1；普通 text/plain 时为 0；正常表单及多一个成员表单时均保留空串。
所有输入第一阶段为空串；第二阶段值保留到第三阶段。两变量在空串状态下计数仍为 1，并非缺失。
公开规则消息、宏值及独立空串/0/1 判断均已记录。全部 API 返回 1，无干预。
源码显示两变量存在分别赋值路径，因此不可永久别名或将所有非错误状态硬编码为字符串 0。
建议独立保存初始空串状态，由真实处理路径更新，通过生成的 SecLang 和解析器/宿主读数公开。
复现执行 ./reproduce.sh；原始 stdout/stderr、输入、可执行客户端、修正前失败版本及命令均保留。
仅原生构建及五例断言通过；未执行 Rust 构建/测试/Clippy/格式检查。本报告不覆盖 XML、
大小限制实测、其他处理器、跨事务状态或完整兼容性。许可证及公告仅检查离线本地材料，非完整实时检索。
