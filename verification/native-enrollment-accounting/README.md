# Native enrollment accounting probe (English)

This isolated C++17 conformance helper uses only the public C++ API from the
locally installed ModSecurity **v3.0.17**. Authority is the unmodified
v3.0.17 library and its public headers; it does not inspect the Rust engine.
The fixed UTF-8 synthetic configuration includes a marker, two chained
SecRule groups with actual extents 2 and 3, two standalone groups, a SecAction,
and five explicitly set properties. The empty configuration is also loaded.
No trusted profile/corpus is loaded and no transaction, network traffic, file
input, or other side effect is used.

Run verification/native-enrollment-accounting/test.sh from any directory.
It builds with pkg-config modsecurity and checks the complete aggregate
output against a known answer. It reports aggregate phase-group, chain, actual retained-member extent, standalone-group, missing-ID and per-phase marker-placement counts plus five
effective settings (including actual mode, argument limit, separator, and body
access values); it never prints rule contents or individual IDs.

For each unique retained non-marker group, chain extent follows the public
`RuleWithActions::m_chainedRuleChild` links until the actual end of the chain;
standalone groups contribute one member. The output includes the member total
and an extent histogram. Marker placements are retained only as aggregate
counts by phase-vector slot. The expected count is based on unique retained non-marker rule objects and
their Rule::getPhase() values. Marker placements are counted separately
because the phase vectors can contain the same marker at multiple offsets;
vector position is not treated as the rule's effective phase. The load return
is the library's actual RulesSet::load result. This small synthetic case is
not a full parser, CRS, compatibility, or equivalence test.
The probe rejects an empty retained inventory and fails if any child link is
cyclic or points to a node without `RuleWithActions`; it never treats an
unsupported child node as a successful end-of-chain.
The vector-offset versus effective-phase distinction is also illustrated in
public PR #711 comment #7752752619:
https://github.com/ADD-SP/modsec/pull/711#issuecomment-7752752619

# 原生规则登记统计探针（中文）

此隔离的 C++17 一致性辅助程序仅使用本机安装的 ModSecurity **v3.0.17**
公开 C++ API。依据是未经修改的 v3.0.17 库及其公开头文件；不检查 Rust
引擎。固定 UTF-8 合成配置包含 marker、实际长度为 2 和 3 的两个链式
SecRule 组、两个独立组、SecAction 及五项显式设置，并加载空配置。不加载可信
profile 或语料，不创建事务、不
发送网络流量、不读取文件输入，也无其他副作用。

可从任意目录运行 verification/native-enrollment-accounting/test.sh。
脚本使用 pkg-config modsecurity 构建，并将完整汇总输出与已知答案比较。
只输出 phase-group、chain、实际保留成员长度、独立组、missing-ID 和按 phase-vector slot 汇总的 marker placement 计数及五项生效
设置（包括实际模式、参数上限、分隔符和请求/响应体访问值）；不会输出规则内容
或单独规则 ID。

每个唯一保留的非 marker 组的 chain 长度沿公开 `RuleWithActions::m_chainedRuleChild` 链接计数至实际末端；独立组计一个成员。输出包括成员总数及长度直方图。Marker placements 仅按 phase-vector slot 汇总。预期计数以唯一保留的非 marker 规则对象及其 Rule::getPhase() 值为依据。
marker placements 单独计数，因为 phase vector 可在多个偏移位置包含同一
marker；vector 位置不视为规则的有效 phase。加载返回值是库实际返回的
RulesSet::load 结果。此合成小例并非完整解析器、CRS、一致性或等价性测试。
探针拒绝空的保留规则清单；若子链循环或链接到非 `RuleWithActions` 节点则明确失败，
不会将不支持的子节点当作成功的链尾。
vector 偏移与有效 phase 的区别亦见公开 PR #711 评论 #7752752619：
https://github.com/ADD-SP/modsec/pull/711#issuecomment-7752752619

## Fixed trusted profile load (English)

`--trusted-profile` is an opt-in fixed-name mode; it accepts no URI or path
argument. This opt-in mode is separate from the synthetic KAT; the KAT script
does not invoke it. It first checks the exact fixed profile's 2,165 bytes and SHA-256
`0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165`, then
loads that path using public `RulesSet::loadFromUri`. The profile preserves the
2,036-byte legacy setup and appends engine On, request body access On, the
13,107,200 and 131,072 request limits, and response body access On last. It
contains 27 ordered Includes under `/opt/owasp-crs-4.31.0`.

The output aggregates unique retained non-marker rules by `Rule::getPhase()`,
chain and missing-ID counts, marker placements, and SHA-256 over canonical
sorted `phase:numeric-id\n` entries with multiplicities. Five effective
settings are extracted from that same RulesSet. No individual rule or ID is
printed, and no read-receipt claim is made. The script does not perform a profile load; independent
verification is deferred until comparison glue is available, not a compatibility
claim.

## 固定可信配置预检（中文）

`--trusted-profile` 是固定名称的可选预检，不接受 URI 或路径参数，且与合成 KAT
分开；KAT 脚本不会调用该模式。生成的替代
配置为 2,165 字节，SHA-256 为
`0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165`。它保留
2,036 字节旧配置，并按顺序追加引擎 On、请求体访问 On、13,107,200 与 131,072
请求限制，最后追加响应体访问 On。此模式先校验启动文件的精确字节身份与结构，再通过公开 `RulesSet::loadFromUri`
加载固定路径。汇总唯一保留的非 marker 数量（按 `Rule::getPhase()`）、chain 和缺失 ID
计数、marker placements，以及保留 multiplicity 的规范排序 `phase:numeric-id\n`
条目的 SHA-256，并报告同一 RulesSet 的五项生效设置。不会打印单条规则或 ID，也不声称
存在读取回执。该模式不属于本次合成 KAT，也未在本次任务中运行；独立验证尚待安排。

The synthetic-only KAT also verifies invalid-configuration rejection and that a
changed canonical identity produces a distinct digest. The script deliberately
does not invoke the trusted profile; that run is deferred until comparison glue
and independent checking are available. English command:
`verification/native-enrollment-accounting/test.sh`.

## Verification fault note (T-1391)

The former fixed-profile comparison used unlike phase axes: Rust enrollment
phase 1 means request headers, while the public native `Phases` enum has
Connection=0, URI=1, RequestHeaders=2 through Logging=6. Native profile bins
and digest phases are now standardized to logical rule phases by mapping
native 2..6 to 1..5; native values outside that domain are counted as invalid,
and the phase bins plus invalid count must cover every unique non-marker
object. The canonical digest is a numeric-sorted multiset of `phase:id\n`
records, preserving repetitions. A shared four-record KAT is asserted in both
C++ and Rust (`8b7a6b...a079c9`). Load return, marker placements and source-read
receipts remain distinct measures. This closes the phase-axis and shared KAT
faults; paired executable comparison of actual profile outputs remains pending.
Rerun scope: native accounting KAT and enrollment-readback unit tests, then
fixed-profile load-only comparison once comparator glue is available. No
transactions or corpus tests were run.

## 验证故障说明（T-1391）

先前固定配置比较使用了不同 phase 轴：Rust 登记 phase 1 表示请求头，而
公开 native `Phases` 枚举依次为 Connection=0、URI=1、RequestHeaders=2 至
Logging=6。native 配置统计和摘要现通过 native 2..6 映射为逻辑规则 phase
1..5；其他值计入 invalid，phase 计数与 invalid 计数必须覆盖所有唯一非
marker 对象。规范摘要按数值排序 `phase:id\n` 多重集并保留重复项。C++ 与
Rust 均验证相同的四记录 KAT（`8b7a6b...a079c9`）。加载返回值、marker
位置数和源文件读取回执仍是不同指标。此修复解决 phase 轴及共享 KAT 问题；
实际配置输出的可执行配对比较器仍待完成。复验范围：native accounting KAT
和 enrollment-readback 单元测试；比较器就绪后再做固定配置仅加载对照。未运行
事务或语料测试。

合成 KAT 还验证非法配置会被拒绝，且更改规范身份会产生不同摘要。脚本刻意不调用可信
配置；待比较胶水和独立核验就绪后再运行。中文命令：
`verification/native-enrollment-accounting/test.sh`。
