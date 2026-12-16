# T-1603 setvar apostrophe literal compatibility / T-1603 setvar 单引号字面值兼容性

## Scope and conclusion / 范围与结论

`setvar` values containing ASCII apostrophe bytes are not necessarily quote delimiters. In an ordinary double-quoted action list, v3.0.17 preserves the two bytes in `setvar:TX.label=''`; it also preserves apostrophes in `'Pear'`, `'Pear Plum'`, a lone apostrophe and an unmatched leading apostrophe. A bare empty RHS is rejected. A quoted *whole setvar argument* (`setvar:'TX.label=Pear'`) instead strips its enclosing apostrophes. These findings apply only to the measured SecAction/simple pass+log SecRule forms and the ordinary action-list context in the attached evidence; no other quote family is claimed.

在普通双引号动作列表中，`setvar` 的值中 ASCII 单引号不一定是引号定界符。v3.0.17 保留 `setvar:TX.label=''` 中的两个字节；也保留 `'Pear'`、`'Pear Plum'`、单独一个单引号及未闭合的开头单引号。裸空 RHS 被拒绝。整个 setvar 参数加引号（`setvar:'TX.label=Pear'`）则去掉包围单引号。结论仅适用于附件中实测的 SecAction、简单 pass+log SecRule 和普通动作列表；不推断其他引号类别。

The Rust mismatch was downstream of generated action-list parsing: the parser retained `TX.label=''`, but both compiler paths used `trim_matches(['\\'', '\"'])` on the entire argument. This removed the RHS apostrophes, produced `TX.label=`, and the existing typed syntax check rejected it as “empty setvar assignment value”. The correction passes the raw parsed setvar argument and strips only a matching pair enclosing the complete argument. The action-list grammar now admits apostrophes as bytes on its bare setvar path, while other action names retain their existing quote grammar. The existing `ends_with('=')` check remains, so a truly empty assignment is still rejected. Runtime assignment and persistent-store code are unchanged.

Rust 差异出现在生成式动作列表解析之后：解析器保留 `TX.label=''`，但两个编译分支都对整个参数调用 `trim_matches(['\\'', '\"'])`。这删除 RHS 单引号并生成 `TX.label=`，随后被原有强类型语法检查以“empty setvar assignment value”拒绝。修复改为传递原始解析参数，并仅去除包围整个参数的匹配引号。动作列表文法在裸 setvar 路径上将单引号作为值字节处理，其他动作名仍使用原引号文法。保留现有 `ends_with('=')` 检查，因此真正的空赋值继续拒绝。运行时赋值及持久存储代码均未修改。

## Evidence / 证据

- Discovery: public PR #825 comment 7759852444, native v3.0.17 accepts the original `GLOBAL.label=''` trigger while Rust rejected it. The comment's original artifact `f1bccb32-cbfa-461f-8769-4a9503b47620` was unavailable to download; the attached Designer evidence explicitly does not claim byte-identical recovery of that full config.
- Native paired-design evidence: `native-source-evidence.tar.gz`, SHA-256 `efc76a7e1e9c64e7628f58be34d4bfeb7c74fd63801c4732aad15395ee0633ef`, artifact `5e7f3a81-db3b-4260-9a3a-8a124ae1606e`. It includes the original-style GLOBAL trigger, minimum fixture, all 56 physical configs, `inputs.txt`, native C++ public-client source, raw stdout/stderr JSON, manifest hashes, environment/build receipts, assertions and bilingual source-only report. Native outcome: unmodified public ModSecurity v3.0.17, 56 configs, 40 accepted/16 rejected, 160 fresh transactions; all recorded assertions pass. See the bundled `literal-forms/REPORT.md` for exact matrix and limits.
- Official executable provenance: bundled `environment.txt` identifies `ModSecurity v3.0.17 (Linux)`, `pkg-config` 3.0.17, Debian g++ 14.2.0-19, `/usr/local/lib/libmodsecurity.so.3`; official archive `/opt/modsecurity-v3.0.17.tar.gz` SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. `official-source-check.json` records byte equality for relevant official parser/setvar sources. No instrumentation or source modification.
- Before: Rust revision `23014024967c30a3843bc6ea4e2e432782ecfbf4`; `cargo test -p modsec --test setvar_unquoted_apostrophes --locked` reproduced `LoadError { line: 2, message: "empty setvar assignment value", kind: Syntax }` on `SecAction ... setvar:TX.label=''`.
- After: Rust checkpoint `997e8f86745a8c85ceda4359a1fd4823355fcd6a` contains the parser/compiler corrections. The permanent integration target replays the identical native `tx-action-pair.conf`, `tx-rule-pair.conf`, and minimum pair/empty files shipped alongside this report. It checks TX bytes, count and later rule observations, fresh miss, expected message ordering and true-empty rejection. The same target additionally covers quoted argument, fruit labels, spaces, lone/unbalanced apostrophe and both SecAction/SecRule paths.

## Reproduction / 复现

Native evidence: extract the tarball and run `cd literal-forms && sh reproduce.sh` in the supplied image. It builds/runs the bundled C++ public client against the same physical configs and `inputs.txt`; raw records and exact commands are included in the archive. Focused native files are `global-action-pair.conf`, `tx-action-minimum_pair.conf`, and `tx-action-minimum_empty.conf`.

Rust: from repository root run `cargo test -p modsec --test setvar_unquoted_apostrophes --locked`. The paired permanent test uses `include_str!` on the physical TX action/rule/minimum configs in this directory and `/miss`, `/hit` input order; native raw outcomes are in the archive. Rust-before is the failure above; Rust-after checks values through `Transaction::tx_get`, observable messages, and typed load error.

Checks on this PR revision are recorded in the PR. Focused target: 3 tests passed after paired fixture additions. Earlier focused check at `f582770459c9b35cc32dca53697565bd0be86b2b` passed 2 tests; nightly fmt check passed; `cargo clippy --workspace --all-targets --locked -- -D warnings` passed after replacing a single-element loop in parser tests. A later broader clean locked workspace build/test remains to be recorded. No dependency changes. No identities, sessions, real data, persistence backend, clocks, policy tests, filtering, interventions or traffic. TX only in Rust post-fix replay; native GLOBAL scope is recorded as a local observation and no persistent-store behavior was changed.

## Limits / 限制

The designer's native matrix is participating design evidence, not independent Rust verification. The Rust permanent replay covers a focused subset of its physical sources, not all 56 native cases. No claim is made for escape families, other quote types, full audit/body/later phases, concurrency, a persistence backend or universal compatibility. The original full #825 input was not recoverable from its artifact. This record is local synthetic fruit-label conformance only.

设计者原生矩阵属于参与设计的证据，不是 Rust 独立复验。永久 Rust 回归仅复播原生物理用例的重点子集，并非全部 56 项。未声称覆盖转义类别、其他引号、完整审计/正文/后续阶段、并发、持久化后端或全面兼容。无法从附件恢复 #825 原始完整输入。本记录仅针对本地合成果实标签兼容性。
