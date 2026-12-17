# T-1835 native common-form measurement / 原版普通表单实测

## Scope and provenance / 范围与来源

Participating designer measurement, NOT independent Rust verification.
No repository changes. Scratch checkout endpoint was
9d1e424df82f2be9184f85a74d6405f441fe2086; no Rust was built or executed.
Only installed unchanged /usr/local ModSecurity v3.0.17 C++ public API,
synthetic offline fruit inputs, shared one loaded RulesSet and six fresh
transactions. No HTTP client/server/network I/O, intervention API, native
host form injection/override, instrumentation, or vulnerability testing.
The URI call is processURI(uri, method, "1.1") despite header parameter naming.

参与设计者的原版测量，不是 Rust 独立验证。未修改仓库，未构建或执行 Rust。
仅使用 /usr/local 安装的未修改 v3.0.17 公共 C++ API，离线合成水果输入；
一个规则集依次创建六个独立事务。未发送网络请求，未测试干预、原版宿主表单
覆盖、插桩或漏洞。processURI 实参依次为 URI、方法、版本。

## Reproduction / 复现

On the mission image kon-modsec:swarm-v2, extract this directory into scratch,
then run ./reproduce.sh. Commands and all inputs are retained in reproduce.sh,
client.cc, rules.conf and fixtures.tsv. Rules are generated identically by the
client, loaded once with RulesSet::load; load result is 40.
Input path: processConnection -> processURI -> addRequestHeader Host,
Content-Type application/x-www-form-urlencoded, exact Content-Length ->
processRequestHeaders -> appendRequestBody (including length zero) ->
processRequestBody -> processResponseHeaders(200,"HTTP/1.1") ->
processResponseBody -> processLogging. Body access On, engine On, audit Off;
only pass/log actions, no disruptive actions.

在任务镜像中解压到临时目录并运行 ./reproduce.sh。源码、精确规则、输入、
构建与执行命令均保留。输入路径如上，正文为普通 URL 编码内容；开启请求及响应
正文访问、规则引擎，关闭审计，仅使用 pass/log 非干预动作。

## Actual outcomes / 实际结果

Build: g++ command passed, no compiler diagnostics.
Execution: passed, all recorded public stage/header/append return values 1.
Postprocessing: check.py passed; six transactions with phase2–5 readback,
macro, rule-hit and fresh-state assertions. No Rust/Cargo/Clippy/fmt commands
were run; those are outside this measurement assignment.

构建成功且无编译诊断；执行成功，各阶段、头部与追加正文返回值均为 1。
check.py 的六事务、阶段2至5读回、宏、规则命中及新事务隔离断言通过。
本任务没有执行 Rust/Cargo/Clippy/格式检查。

Keyed public collection resolve("fruit", &values), after phase2 through phase5:

| case | ARGS:fruit | ARGS_GET:fruit | ARGS_POST:fruit |
|---|---|---|---|
| post-mixed | apple, plum, pear | pear | apple, plum |
| get-mixed | apple, plum, pear | pear | apple, plum |
| post-body | apple, plum | absent | apple, plum |
| post-empty | pear | pear | absent |
| get-query-repeat | plum, pear | plum, pear | absent |
| fresh-empty | absent | absent | absent |

For mixed cases, phase1 contains only query pear; form fruit values appear at
phase2 and remain through phase5. GET with the same raw body and content type
has the same form behavior as POST. The host header label changes only H in
the logged macro. Query/body duplicates are retained, with the measured keyed
resolve order shown above (reverse of insertion/wire order for these keys).
Do NOT relabel these native observations as preserving wire order.

For body-containing cases, ARGS_POST:empty has count1 with empty string from
phase2 onward; ARGS_POST:missing count0. Empty raw body has no POST entries.
The empty macro expands identically for empty and absent; the count rule and
public collection readback distinguish them. The final fresh transaction has
no values at every phase. Macros use apple for both A/P in mixed/body cases;
query-only repeated macro A=plum. All ordinary @streq pear/plum/apple ARGS
rules and plum/apple ARGS_POST rules hit when those values are present at the
applicable phase. Retained m_rulesMessages has phase, rule ID, message, data.

混合输入阶段1仅见查询值 pear；阶段2解析正文，阶段3至5保留结果。普通 GET 正文
与 POST 正文行为一致。宿主头水果标签只改变宏日志 H。重复值均保留，但实测按键
resolve 的顺序为表中顺序，不能声称与原始输入顺序一致。正文 empty= 在阶段2后
存在且值为空，missing 不存在；空正文无 POST 项。宏无法区分不存在与空值，
计数规则和宿主读回可以。最后新事务所有阶段均无残留。宏和规则实际命中及读回
详见 outcomes.txt；m_rulesMessages 保留阶段、规则 ID、消息和数据。

## Evidence and limitations / 证据与局限

outcomes.txt is complete stdout; run.stderr preserves original native server
log fallback messages, including nondeterministic synthetic transaction IDs.
No normalization or suppression was applied. Those fallback warnings are
expected with no server log callback and log actions, not execution failures.
Only explicitly allowlisted versions/build settings/library paths were
collected; no full environment or cache/credentials were captured.
environment.txt records runtime linkage and tar/library hashes.
Executable client, build diagnostics and assertion checker are included.

This is a common query/raw-urlencoded control, not an equivalence claim for
Rust-only explicit descriptors (including empty override), request-aware
extensions, typed errors, raw data API distinctions or arbitrary repeated-key
ordering. No Rust discrepancy was established here, so no compatibility Gap
is independently opened/closed by this artifact. Author should retain this
control alongside its own Rust discrepancy, §5.5 record and permanent tests.

Native-source review for reproduction used public header APIs and
src/anchored_set_variable.cc to determine ownership of resolve outputs
(the client deletes allocated VariableValue copies). The installed source
archive hash matches the specified f283b33d... reference exactly.
License/source and known advisory check used locally published upstream
LICENSE (Apache-2.0), SECURITY.md and release CHANGES; excerpts retained.
CHANGES lists fixes CVE-2026-52761/CVE-2026-52747 for 3.0.17 and earlier
CVE-2026-42268/CVE-2026-30923. This is not a current global advisory database
audit, makes no absence-of-advisories claim, and adds no dependencies.

No project-authored Rust FFI/unsafe is added or exercised by this artifact.
Indirect §6.4 effects of the author's transaction/borrowing changes cannot
be determined from this native-only measurement; Driver/author must assess
actual affected Rust objects at the PR head. No Safety proof is claimed.

完整 stdout、未规范化的原版 stderr（含合成事务随机 ID）、可执行客户端、构建
诊断及断言程序均已保留。未设置日志回调而使用 log 动作产生的日志不是执行失败。
仅记录允许的非敏感版本、构建设置和路径。此证据仅覆盖公共查询加原始 URL 编码
正文路径，不验证 Rust 专属覆盖、扩展、类型错误或所有重复值顺序。本测量未确认
Rust 差异，不能据此关闭 Gap。建议与作者自己的反例和永久测试共同保存。
许可证、来源及已发布公告仅检查本地官方 LICENSE、SECURITY.md 和 CHANGES；
未执行全球实时公告数据库审计，未声称不存在公告，未新增依赖。本任务没有改动或
验证项目 Rust unsafe/FFI；作者及 Driver 仍须按实际 PR 影响评估间接 §6.4 对象。
