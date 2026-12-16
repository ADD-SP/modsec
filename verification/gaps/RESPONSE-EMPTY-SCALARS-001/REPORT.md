# T-1404 native participating design measurement

This is native-side participating design evidence, not independent verification/review. No Rust was run or changed. No repository source changes, native instrumentation, external traffic, corpus, or security testing. All inputs are synthetic ordinary fruit transactions. Agent-3381 owns paired Rust measurements and any engineering/gap updates.

## Reproduction and identity

`bash /tmp/T-1404-native-pre-response/commands.sh` compiles `native.cpp` using `g++ -std=c++17 -Wall -Wextra` plus installed `pkg-config --cflags --libs modsecurity`, then executes `./native rules.conf > raw.out 2> raw.stderr`. `python3 assert_results.py` checks actual public observations. Run `./native minimal.conf > minimal.out 2> minimal.stderr` for the reduced three-predicate case. No production dependency is added; this executable is a scratch reference client only.

`environment.txt` preserves compiler, kernel, reference version, linked libraries, archive/library SHA256s and mounted repository SHA. Mounted repository SHA is context only, not a claimed Rust comparison revision. Native runtime reports ModSecurity v3.0.17 (Linux), pkg-config 3.0.17, installed `/usr/local/lib/libmodsecurity.so.3`. Official source archive SHA256 f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50. Native local public headers/source and LICENSE are available under `/opt/modsecurity-3.0.17`; source-license.txt records Apache 2.0 license identity. No dependency additions or upgrades, so no Rust registry/advisory admission claim is made. This narrowly bounded behavior measurement does not assess known security advisories.

Shared physical config: `/tmp/T-1404-native-pre-response/rules.conf`, SHA256 e823aab64312880e5adf63b99faf1113d7aabf66622572a1bed4703b10238a06. Exact file was sent to author for byte-identical paired execution. It contains engine On/audit Off, 44 explicit `pass,log` rules/actions, distinct labels and IDs, phases 1 and 3. Each scalar has a direct empty predicate, direct positive/nonempty negative controls, unconditional TX assignment, and corresponding TX reader predicates, plus a delimited snapshot per phase. Every rule logs retained message data, not undocumented internals.

## Measured results

Native LOAD=44, parser error empty. One ruleset reused for three fresh transactions in order: absent Content-Type, ordinary `Content-Type: text/plain; charset=utf-8`, fresh absent. Each transaction calls processConnection, `processURI("/fruit","POST","1.1")`, adds Host fruit.invalid, processRequestHeaders, processRequestBody, optional addResponseHeader, then processResponseHeaders(201,"HTTP/1.1"). No response exists before phase 1. All phase/input operation returns =1.

- Phase 1 of all three: direct empty AND TX empty readers match RESPONSE_STATUS, RESPONSE_PROTOCOL and RESPONSE_CONTENT_TYPE; all delimited values `<>`, assignments `<>|<>`. Positive 201, HTTP/1.1, text/plain and negative not-fruit rules do not match.
- Phase 3: status/protocol direct and TX positive readers match 201 / HTTP/1.1. Empty and not-fruit predicates do not match for those two.
- Phase 3 absent Content-Type: direct and TX empty readers both match, logdata `<>`. Ordinary media case: both direct and TX normal readers match `text/plain`; logdata is the media token, not its charset suffix. Fresh absent matches first absent exactly: nothing carries between transactions.
- Public retained `tx.m_rulesMessages` contains ten phase-1 messages, then ten appended phase-3 messages. The original ten survive unchanged in order/data after phase 3; they are not re-expanded to future response values. `assert_results.py` checks the exact IDs, total retained sequence, and delimited snapshot values.
- Minimal config LOAD=3 preserves phase-1 direct empty status/protocol predicates and phase-3 direct empty absent Content-Type; supplied ordinary Content-Type no longer matches that empty predicate. Original and minimal inputs/raw outputs are retained separately.

Important fixture discovery: quoted operator string `"@streq "` with no operand is rejected by v3.0.17 at initial loading, not a valid empty-string comparison here. Initial failed config/raw diagnostics are preserved as rejected-empty-streq.conf/.out. Accepted fixture therefore uses ordinary regex predicate `@rx ^$` to distinguish a present empty candidate from no candidate. This is a fixture correction, not a behavior discrepancy or engine fix.

## Limits and follow-up

Only exact synthetic sequences above were measured. Public RuleMessage fields m_rule.m_ruleId, m_message, m_data are used. No hidden or private state, no instrumentation. Runtime-generated IDs/timestamps in stderr are retained raw; no normalization is needed for the public semantic outputs. No claim about empty response protocol attachment, alternate status codes, response bodies, MIME/size policy, multiple headers, persistent state, unsupported variables, or whole-engine compatibility. Rust discrepancy/fix scope must be based on author's real paired outcomes; these native observations alone do not establish a Rust discrepancy. Existing response_content_type.rs, setvar_response_macros.rs and T1176 retained metadata gap were read for scope; no previous expectations were replaced here.

## 中文摘要

本报告是参与设计的原版 C++17 行为实测，不是独立复验或审查。未修改仓库、Rust 或原版实现，未产生外部流量。共享规则文件及源码、命令、环境、原始日志均保留。

三个新事务按无 Content-Type、有普通 `text/plain; charset=utf-8`、再无 Content-Type 的顺序运行。请求阶段 RESPONSE_STATUS、RESPONSE_PROTOCOL、RESPONSE_CONTENT_TYPE 的直接空串谓词及 TX 读回均命中，宏日志为 `<>`，未来正常值不泄漏。响应阶段提供 201 和 HTTP/1.1 后，直接及 TX 正常值谓词命中；无 Content-Type 时直接及 TX 空串谓词命中，有普通类型时命中 text/plain。新事务无泄漏。响应阶段保留的前十条请求阶段消息顺序和数据完全不变，再追加十条响应消息。

原版拒绝无参数 `@streq `，因此有效配置使用普通空串正则谓词 `@rx ^$`；失败输入另行保留。结论仅适用于上述实测范围，不代表 Rust 差异已确认，也不代表整体兼容性证明。Rust 作者负责同文件配对实测、差异登记及回归。
