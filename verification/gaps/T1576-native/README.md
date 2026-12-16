# T-1576: several ordinary fruit-label native measurement

## Scope / 范围

Participating-design measurement only; not independent verification, not Rust implementation. This follow-up measures only the several-candidate split requested by agent-3758. Existing single-label artifact 9434cb1d-43da-4f6c-a70b-c353b760a765 was recovered, not rerun. Public unchanged local v3.0.17 C++ API, offline synthetic assignments/pass/log only. No repository edits, instrumentation, network traffic, external interactions, or intervention testing.

本记录仅为参与设计的原生测量，并非独立复验或 Rust 实现。此次仅测量作者要求的多个候选标签；已有单标签记录未重跑。使用本地未修改 v3.0.17 公开 C++ API、离线合成赋值及 pass/log，不修改仓库、不插桩、不发送流量。

## Exact input and observation / 输入与结果

Twelve exact .conf files included. Each macro uses its own family, avoiding interactions between macro reads:
- plural: MATCHED_VARS_NAMES
- singular: MATCHED_VAR_NAME
- values: MATCHED_VARS

Common configuration: SecRuleEngine On; SecAuditEngine Off; phase 1; pass, log (seed: nolog). Seed assigns tx.kiwi=pear, tx.nectarine=pear, tx.papaya=pear. Match targets TX:kiwi|TX:nectarine|TX:papaya with @streq pear. Matching rule copies its macro to TX.apricot; following SecAction reads both direct macro and TX.apricot. Miss uses @streq mango; absent targets unassigned TX:lychee|TX:melon|TX:orange; empty omits seed and SecRule.

All 12 configs accepted (load=4; empty load=2); each reused for two fresh transactions (24 total). All processConnection/processURI/processRequestHeaders return 1. No headers/bodies. Input URI /fruit, method GET, version 1.1; loopback addresses are local API data, no sockets opened by client.

| Observable retained msg AND logdata | plural | singular | values |
|---|---|---|---|
| initial SecAction | empty=[] | empty=[] | empty=[] |
| matching SecRule | match=[TX:kiwi] | match=[TX:papaya] | match=[pear] |
| later SecAction | later=[] copy=[TX:kiwi] | later=[] copy=[TX:papaya] | later=[] copy=[pear] |
| fresh miss/absence/empty, later action | later=[] copy=[] | later=[] copy=[] | later=[] copy=[] |

Fresh miss and absence have no matching-rule message. Second fresh transaction identical to first in every configuration. Public tx.m_rulesMessages is read AFTER the whole phase, retaining original msg/data; thus subsequent empty context does not erase prior message content. Later copy field causally demonstrates TX retention, not persistence of direct matched macros.

**Measured plural and singular differ with several matching candidates. Plural expression is a single TX:kiwi, NOT a joined list; no delimiter is observed.** This does not license any evaluator/header ordering or replay change. All three seeded values are pear, so the values control cannot distinguish which matching value was projected.

十二个配置均成功加载，每个执行两个全新事务，各阶段返回 1。多个候选匹配时，复数名称宏为 TX:kiwi，单数名称宏为 TX:papaya，复数值宏为 pear；msg 与 logdata 完全相同。后续 SecAction 的直接宏为空，匹配时复制到 TX.apricot 的值保留；未匹配、缺失、空上下文均为空。第二个事务完全一致。复数表达式没有连接成列表，不能据此修改求值、头顺序或重放。三个值均为 pear，不能区分复数值选择了哪一个候选。

## Reproduce / 复现

Download this source-only archive, unpack under /tmp, producing /tmp/t1576-several. Use the exact configs, not regenerated approximations.

```sh
c++ -std=c++17 -Wall -Wextra /tmp/t1576-several/consumer.cc \
  -o /tmp/t1576-several/consumer $(pkg-config --cflags --libs modsecurity) \
  >/tmp/t1576-several/build.stdout 2>/tmp/t1576-several/build.stderr
/tmp/t1576-several/consumer /tmp/t1576-several/*.conf \
  >/tmp/t1576-several/raw.txt 2>/tmp/t1576-several/stderr.txt
```

Build command exit=0, no diagnostics. Native run exit=0. Source is identical to previous public consumer (SHA-256 e91ff21cf8d46f503f2c6831d509c4df055f6eb6d4d2060081157695d451ff5a). Includes rule_message.h, reads m_rule.m_ruleId/m_message/m_data; processURI order is URI, method, version. stderr.txt preserves normal native log lines; do not compare generated transaction IDs literally. raw.txt is unnormalized retained fields.

Rust build/tests/Clippy/format: NOT RUN (native-only assignment); no Rust revision claimed. Primary moving repository snapshot 9057591bffae2a935bc97cf2cf050ba09b0b666a is irrelevant to measured native semantics. No PR or source change.

## Environment, sources, license, advisory limits

Scratch container 014763be-a391-4383-bc0e-2ece48636372, default image/preheat. environment.txt records UTC, compiler, kernel, pkg-config flags/version, runtime library resolution, configured component macros and local source notes. pkg-config and runtime whoAmI report 3.0.17; /usr/local/lib/libmodsecurity.so.3. Reference archive SHA-256 f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50; all 920 archive .cc/.h members match /opt/modsecurity-3.0.17 exactly. Git metadata is absent there (recorded), not a source mismatch. No reference source modified.

Local LICENSE identifies Apache-2.0. Local CHANGES/SECURITY.md checked as published release/advisory-policy evidence only; no advisory reproduction, discovery, or current online exhaustive audit. This native reference is not a production dependency; no Rust dependency change, no cargo audit/deny necessary or run.

## Limits / 限制

Only explicit TX selectors, phase 1 and same-phase later action; no unkeyed/header iteration, selection changes, response context, chains, keyed macro access, error diagnostics, later phases, or retained collection API measurements. No general order/delimiter guarantee beyond these exact expressions. No Rust before/after here; author must consume these same files and preserve paired public Rust results. Participating measurement cannot close independent verification requirements.

仅覆盖明确 TX 选择器、第一阶段及同阶段后续动作；不覆盖头迭代、响应、链、带键宏、错误诊断或其他阶段，不宣称通用顺序或分隔符保证。作者须用同一文件保存 Rust 公开 API 前后结果；本记录不代替独立复验。
