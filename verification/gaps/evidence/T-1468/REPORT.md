# T-1468 participating designer: ordinary metadata readback

Author-side initial evidence, NOT independent verification or acceptance. No product edits.
Measured Rust revision: task workspace.base / actual checkout `31ae3aa5306ce46c75b8a64d642f028ca6510a20`.
Source public report: ADD-SP/modsec PR #774 comment #7756330756, preserved as JSON.
Only its public fixture/observations were used; inaccessible prior archive download was not relied on.

## Scope and method

128 shared physical synthetic configuration files: ASCII `kiwi` / UTF-8 `🥝李`, LF / CRLF, `nolog` / separate `log` variant, unmatched final inner single quote / valid quote / trailing comma / omitted outer double quote. Each combination has four suffix forms: newline EOF, no terminal newline, next ordinary declaration with `msg:'next-pear'`, next ordinary declaration with `msg:next-pear`. The EOF nolog inner configurations preserve the exact public quoted source text with corresponding label and line ending (no terminal newline); additional newline forms record the effect of that byte explicitly.

Both clients receive the same sorted shell glob, read the SAME files as bytes/text without rewriting, and create a fresh ruleset per file. Each successful load gets TWO separate GET `/fruit` transactions, HTTP 1.1 for native; native calls processURI(uri, method, version), then processRequestHeaders. Rust uses Request::with_uri(method,uri), then process_request_headers. There is no native connection/header/body/logging call and no request data beyond these synthetic method/URI values. Native enrollment is public RulesSet.m_rulesSetPhases inventory; index 2 is native request-headers phase, Rust inventory calls it phase 1. Messages use installed rule_message.h, tx.m_rulesMessages, m_rule.m_ruleId, m_message and m_data; Rust uses messages(). No instrumentation or modified reference library.

The first run had 64 newline/next-quoted cases; 32 no-newline EOF controls and 32 next-unquoted controls were then added, using unchanged clients. Final output contains all 128. Initial smaller output is retained separately, not added to counts.

## Observations

| Family | Native accepts | Rust accepts | Cases |
|---|---|---|---:|
| Valid metadata | yes | yes | 32 |
| Omitted outer quote | yes | yes | 32 |
| Trailing comma | no | no | 32 |
| Inner quote, next quoted msg | no | no | 8 |
| Inner quote, EOF or next unquoted msg | yes | no | 24 |

104/128 acceptance classes agree, 24 differ. Shared rejection does NOT establish reason equivalence. Full errors and per-case inventory/message output are preserved. No partially loaded ruleset is executed after rejection.

Native unmatched msg at EOF keeps the literal final DOUBLE QUOTE. For log kiwi/no-newline: `6b69776922`; LF-ending: `6b697769220a`; CRLF-ending: `6b697769220d0a`. UTF-8 is preserved in the same manner. nolog enrolls 98641 but retains no message in either fresh transaction. data is empty. Native processURI and request-header returns are 1 on successful runs; Rust returns Ok(Continue) on mutually accepted configurations.

A following normal declaration whose msg has single quotes causes native load failure (Expecting an action, got next-pear...). A following declaration with unquoted msg value is instead swallowed into the first msg: native accepts and enrolls ONLY 98641; no independent 98642 rule/message exists. Retained msg is the literal suffix after the first `msg:'` through physical EOF, including both declarations' outer quotes and physical line endings. The nolog counterpart still has no retained messages. This is independently checked from public enrollment and transaction records, not inferred from a load return alone.

Valid/omitted-outer controls independently enroll 98642 when present and retain its `next-pear` message, regardless of first rule's nolog. All 64 mutually accepted cases have matching ordered msg/data records in both transactions. No state leakage was observed in these two fresh transactions. `analyze.py` asserts every successful native inventory and exact message/data bytes against original fixture bytes and checks both transaction outputs; per-case.csv preserves all case outcomes.

## Recommendations

Do not implement only per-line tolerance or trim the unmatched quote to the label: that loses the literal outer delimiter/newline and wrongly enrolls following rules. Preserve full-source token boundaries for this metadata case, including EOF and subsequent ordinary declarations, while retaining valid quote, omitted outer quote, and trailing-comma distinctions. Add regression assertions for retained bytes and separate following-rule enrollment, not acceptance alone. This is a measured narrow design recommendation, not a claim about arbitrary actions or all quoting syntax.

## Environment, sources, commands, checks

`environment.txt`, `modsecurity.pc.txt`, native-ldd.txt and native-config.status record compiler, runtime, optional linked libraries and build configuration. Installed runtime reports ModSecurity v3.0.17 (Linux); pkg-config reports 3.0.17; native source archive matches required SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. Rust 1.100.1, Cargo 1.100.1, g++ 14.2.0; Cargo.lock included unchanged. No dependency additions/upgrades, therefore no new release-age admission set.

Native LICENSE Apache-2.0 and Rust workspace license/source declaration inspected. Published known-advisory identifiers were checked read-only in installed upstream CHANGES (copied with recorded matches); no online freshness check or vulnerability reproduction. No clean-security assertion. Failed attempt to download public prior evidence artifact returned `artifact unavailable`; local upstream sources suffice for this bounded check. cargo audit/deny not run and not required.

Exact commands: commands.sh; sources: native.cpp, rust.rs, generate.py, analyze.py; all rule bytes: fixtures/ with fixture-hashes.txt. Final native build and execution exited 0; locked Cargo example build/execution exited 0; analysis exited 0. Native-build.log and rust-build.log are separate. No test filters, test suites, workspace build, Clippy, formatting or coverage were run or claimed; this assignment is a paired scratch probe, not product acceptance. No commits/checkpoints or GitHub writes. Native stderr is retained raw, including default host warning logs with nondeterministic transaction IDs; byte comparisons use public retained messages without normalizing msg/data.

## Limits

Only ordinary final msg metadata and specified adjacent-declaration controls were measured. No broad malformed-input exploration, corpora, traffic, networking, security work, instrumentation, production FFI, or product edits. Native stdout and stderr, Rust stdout/build stderr, fixture bytes, hashes, commands, clients and environment are archived; executables are excluded. HTTP outcomes beyond these public stage returns, audit sinks, other phases/variables/actions, rule removal, or complete compatibility are not established. This participating evidence cannot replace an independent review/verification of any later fix.
