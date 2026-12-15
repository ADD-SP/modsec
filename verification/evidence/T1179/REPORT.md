# T-1179 native public API measurements

Scope: participating design evidence only, not implementation or independent verification.
No repository edits, instrumentation, network traffic, live interactions, or security testing.
Only unchanged local /usr/local v3.0.17 public C++ API and synthetic fruit.

## Reproduce
Extract the archive in a scratch directory in the documented reference image.
Run bash reproduce.sh. Physical input path is ./uris.txt; configurations are
./keyed.conf and ./bare.conf; the SAME configuration bytes can be fed to Rust.
client.cpp loads each physical config with RulesSet::loadFromUri. Each URI line
creates a fresh Transaction against a reused ruleset and calls
processURI(uri, "GET", "1.1"), then processRequestHeaders().
No processConnection or real socket is used. No body/response/logging phase.
The script separately compiles and executes keyed/bare runs; all exit 0.
No Rust execution was assigned or performed; Cargo build/tests/Clippy/fmt N/A.

One assigning statement only:
setvar:'tx.trace=%{tx.trace}|%{MATCHED_VAR}'.
No initialization assignment. An absent TX value expands empty. The second rule
only observes TX:trace with @rx; it does not assign. First rule @rx matches all
the measured fruit values, t:none. Both rules log. Retained metadata is printed
directly from tx.m_rulesMessages: m_rule.m_ruleId, m_message, m_data.
Public host lookups before evaluation separately print bare resolve, selected
resolve("fruit"), and resolveFirst("fruit"); allocated lookup copies are deleted.

## Measured results
All 24 transactions: load=2 per config, no parser error, both phase returns=1,
no intervention, status=200. Full unnormalized outcomes: keyed.raw, bare.raw.
Each successful direct-rule match retains ONE message reflecting the LAST
matching candidate, not one message per candidate. m_message and m_data agree.
Terminal TX trace message and public TX resolveFirst agree.

Abbreviations p=pear, u=plum, l=lime below; actual raw output uses full labels.
Query (without /fruit?) | selected trace | bare trace | last selected / last bare
--- | --- | --- | ---
fruit=p&fruit=u | u,p | p,u | fruit=p / fruit=u
fruit=u&fruit=p | p,u | u,p | fruit=u / fruit=p
fruit=p | p | p | fruit=p / fruit=p
none | absent | absent | no messages
apple=p&berry=u | absent | p,u | none / berry=u
berry=u&apple=p | absent | u,p | none / apple=p
fruit=p&berry=l&fruit=u | u,p | p,u,l | fruit=p / berry=l
fruit=u&berry=l&fruit=p | p,u | u,p,l | fruit=u / berry=l
berry=l&fruit=p&fruit=u | u,p | l,p,u | fruit=p / fruit=u
fruit=p&fruit=u&berry=l | u,p | p,u,l | fruit=p / berry=l
fruit=p&fruit=u (fresh repeated) | u,p | p,u | fruit=p / fruit=u
none (fresh after repeated) | absent | absent | no messages

Trace strings actually start with "|" and use "|" separators, e.g. |plum|pear.
Public selected lookup exactly agrees with selected candidate order; first
lookup returns the last-arriving same-key value. Public bare lookup exactly
agrees with bare candidate order for every measured fixture.

Crucial limitation: bare is NOT universally query-arrival order: interleaved
duplicates are grouped in the measured matrix. Reversing an entire bare
collection is contradicted. Different-name two-member swaps retain arrival
order here; no evidence to globally reverse different-name order. These small
fixtures do NOT prove general hash iteration behavior for arbitrary names,
counts, collisions, or rehashes. Source excerpt shows distinct keyed push_back
vs bare insert(begin) paths on unordered_multimap; use that as explanation,
not as additional measurements or a universal ordering guarantee.
No GET+POST, ARGS, name capitalization, regex selector, exclusions, empty values,
transforms, or two-assignment interactions measured. Do not generalize thereto.

## Provenance and boundaries
environment.txt records runtime version, compiler, OS, linked components, source
tar SHA256 and library hashes. The tar SHA matches mission f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
anchored_source_excerpt.txt is a read-only upstream excerpt, not instrumentation.
source-license-advisory.txt records local source/license/advisory inspection.
Apache 2.0 upstream; no new project dependencies. Offline inspection is not a
current online advisory database check. Reference C++ stays scratch-only; no
production libmodsecurity dependency.

Consultation attempt to agent-2833 failed with "recipient unavailable".
Thus original T1169 published fixture not obtained in this turn; author must
preserve it when available. Findings sent directly to active author agent-2856.

## 中文摘要
仅测量未修改的本地 v3.0.17 公开 C++ API；不修改仓库、不插桩、不联网。
每行 URI 创建全新事务；同一规则集复用。仅一个 TX 赋值语句累积候选值。
fruit=pear&fruit=plum：选定 ARGS_GET:fruit 顺序 plum,pear，裸 ARGS_GET
顺序 pear,plum；交换输入值后两者相应交换。保留的消息反映最后匹配值。
单值一致；无值没有 trace 或消息；新事务无泄漏。
混合 fruit=pear&berry=lime&fruit=plum 的裸顺序是 pear,plum,lime，
不是原始到达顺序；因此不能全局反转集合，也不能断言裸集合始终为到达顺序。
不同名称的双值及其交换保留本次输入顺序。所有原始结果、规则、客户端源码、
可执行文件、编译环境及重现脚本均已保存。未测 Rust，不构成独立复验或完整兼容证明。
