# LOGDATA-NESTED-COLLECTION-001 — nested collection selector brace behavior

- Category: semantic difference (retained logdata expansion)
- Status: bounded implementation and regression added; independent review/retest pending
- Found on: `32f4de7bf254ef3c77f707ca2ebbb70544fdb1c6` (public comment's reported Rust checkout)
- Related public evidence: PR #528 issue comment `7741513067`; related ordinary IP member work is tracked separately in `IP-MEMBER-LOGDATA-001.md` (#547 scope is not broadened here).

## Original report and evidence

The public report says a shared fixture with `logdata:%{IP.%{TX.key}}` returned retained native data `}` for a transaction with absent `TX.key` and another whose rule assigned `TX.key=mango`; Rust instead returned typed `State(InvalidMacro("IP.%{TX.key"))` and retained no message. Exact historical fixture bytes were unavailable. The verbatim report is preserved in Designer archive `c932e853-5a53-4c9a-9e5a-a5526a8f7754` (`t982/original-public-comment.txt`). The participating Designer's complete measurements and controls are in that archive (SHA-256 `4bffcfa6396a94d92948402b37769acc12bca7c5b10a0e09de33a0598776eb17`); they are not independent verification.

Designer explicitly reconstructed, rather than claimed byte-identical, the 228-byte public case from the comment description. Four fresh GET `/read` transactions shared a ruleset: absent key, in-rule mango key, in-rule pear key and absent key. Native v3.0.17 loaded two rules; each retained rule 929104 with empty message and data `}`. Its separate 18-rule control config recorded 64 additional outcomes: nested IP/TX dot and colon forms stayed `}` regardless of TX.key presence/value; prefix/suffix stayed (`peach}`, `}plum`, `peach}plum`); ordinary `%{IP.mango}` / `%{IP:mango}` returned `ripe`, missing IP members returned empty, ordinary TX key reflected each fresh transaction, and nested followed by ordinary TX produced `}/`, `}/mango`, `}/pear`, `}/`. Native build, public-client source, exact fixtures, raw outputs and assertions are in the archive. No historical fixture identity, expiry behavior, or recursive nested lookup is inferred.

The bounded observed interpretation is first-close tokenization: the nested-looking collection member is not recursively evaluated, its missing member expands empty, and the unmatched outer closing brace remains literal. The implementation recognizes only nested-looking IP/TX collection selectors in retained logdata; it does not suppress errors for malformed ordinary selectors or other macro contexts. This preserves #547 ordinary dot/colon member projection as a separate path.

## Permanent regression

`crates/modsec/tests/ip_member_logdata.rs::nested_collection_member_syntax_matches_native_flat_brace_expansion` covers absent and in-rule-present TX key; IP/TX dot/colon forms; prefix and suffix; it asserts `}|}|}|}|peach}plum`. Existing test `ip_member_macro_in_logdata_reads_store_across_fresh_transactions` protects ordinary IP projection. The lower-level state regression also asserts nested form, prefix/suffix and following ordinary selector while retaining the malformed ordinary IP selector error.

- Targeted reproduction: `cargo test --locked -p modsec --test ip_member_logdata`
- Observed locally: 2 tests passed. Native controls are Designer evidence above, not a new independent native run by this author.
- No dependencies or lockfile changes.

## 中文摘要

类别：保留 logdata 的语义差异。状态：已加入有界实现及回归，等待独立审查/复验。发现版本为公开评论报告的 `32f4de7bf254ef3c77f707ca2ebbb70544fdb1c6`。原始报告是 PR #528 issue 评论 `7741513067`；参与设计者完整测量归档为 `c932e853-5a53-4c9a-9e5a-a5526a8f7754`（SHA-256 `4bffcfa6396a94d92948402b37769acc12bca7c5b10a0e09de33a0598776eb17`），不属于独立复验。

历史输入不可取得；设计者明确说明 228 字节配置是按评论重建，并非声称与历史输入逐字相同。四笔新 GET `/read` 事务依次测试缺失、规则设置 mango、设置 pear、再次缺失的 TX.key。原生 v3.0.17 每次均保留 929104，data 为 `}`。另一个 18 规则控制配置含 64 项额外观测：嵌套 IP/TX 点号和冒号形式不因 key 存在而变化；前后缀保留；普通 IP 成员正常命中/缺失为空；普通 TX 读取反映各事务状态；嵌套后接普通 TX 得到 `}/`、`}/mango`、`}/pear`。源、配置、原始输出和断言都在归档中。没有推断历史原始配置、过期行为或递归嵌套查找。

有限实现解释为首个右花括号终止 token：嵌套样式不递归求值，缺失成员展开为空，多出的右花括号保留为文本。只针对 retained logdata 的嵌套 IP/TX selector，不放宽普通格式错误或其他宏上下文的错误处理。#547 普通点号/冒号成员投影仍由独立既有逻辑负责。

永久回归位于 `crates/modsec/tests/ip_member_logdata.rs`，覆盖 key 缺失与规则内设置、IP/TX 点号/冒号、前后缀；原有普通 IP 投影测试继续保留。定向命令 `cargo test --locked -p modsec --test ip_member_logdata` 本地通过 2 项。原生结果来自参与设计者，不是本作者新做的独立原生运行；无新增依赖或锁文件改动。
