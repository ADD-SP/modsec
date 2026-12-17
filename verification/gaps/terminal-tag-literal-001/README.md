# T-1943 participating-designer paired measurement

## T-2365 physical continuation follow-up

The targeted physical backslash-continuation mismatch and its still-open
following-declaration residual are documented bilingually in
[`T-2365-paired/README.md`](T-2365-paired/README.md). The complete participating
before/after source and raw/normalized evidence archive is retained there.

Measured author PR #970 head: 6b512c948d355bd25a258a48ea057a4b70988f99.
Measured actual task base: 80dbd44d69ce917f379a0a4b1d8695a44581f63b.
This is supplemental participating-design evidence, NOT an independent review,
approval, merge decision, broad compatibility statement, or gap closure.

## Actual results

53 deterministic configurations / 119 physical files were actually loaded by
freshly compiled public API clients in clean scratch container
7089b644-049e-4c3f-8693-4825d3096d12 (clean=true, preheated_from=null).
Every client reads the SAME physical fixture paths and manifest.
- Unmodified installed native v3.0.17: 53 accepted, 0 rejected; 212 fresh
  transactions, 1272 phase snapshots.
- Author head: 45 accepted, 8 rejected; 180 fresh transactions, 1080 snapshots.
- Task base: 12 accepted, 41 rejected; 48 fresh transactions, 288 snapshots.
- All 45 head-both-accepted configurations agree with native on ordered retained
  message rule IDs, text, data and every tag occurrence/byte across all snapshots.
  All 12 base-both-accepted configurations likewise agree.
- 90 head static-label-to-retained readbacks are true, as are 24 at base;
  exact static message/tag hex, duplicate order and absent-ID Unknown are checked.
- Accepted native phase returns are 1; accepted Rust phase returns are
  Ok(Continue). These alone are not the verdict: independently constructed known
  answers for positive and negative transactions, exact labels and tag order are
  verified too.
- Input bytes/hashes remained unchanged. See summary.json, comparison.json and
  raw/validation.stdout. Validation succeeds while explicitly recording the eight
  remaining load differences; it does NOT mean full parity.

Original #937 comment 7780515251 / rule 97603 was recreated byte-for-byte:
engine line + continued REQUEST_METHOD rule with physical LF, no final newline.
It now accepts at author head and native; task base rejects. The matching PATCH
retains ID 97603, empty message/data and one tag:
6261736b65742e6e6f74652d36382122 (basket.note-68! followed by double quote).
POST and GET retain no messages; a second fresh PATCH reproduces the same tag.

## Remaining ordinary-label discrepancy (not newly introduced)

Eight reconstructed configurations are native-accepted but head-rejected with
invalid action list: six prior-sibling cases and two direct minimized controls.
Each has a complete preceding tag before the unclosed terminal tag.
Smallest directly executed control inputs/direct-prefix-1/root.conf is:
    SecRuleEngine On
    SecRule REQUEST_METHOD \
     "@streq PATCH" "id:97603,phase:1,pass,log,tag:'apple',tag:'basket.note-68!"
There is NO final newline. Native retains tags in order:
6170706c65
6261736b65742e6e6f74652d36382122
Head and base reject. The direct-prefix-2 control repeats apple twice before the
terminal tag and has the same load difference. Closed duplicate-tag controls
accept on both sides and preserve apple/apple/basket ordering.

Narrow source inspection (no edits): action_list.rs terminal_tag prefix excludes
the first ,tag: sequence, rather than recognizing complete preceding tag actions.
This accounts for the observed inability to reach the final unclosed tag.
The direct controls distinguish this prefix issue from Include ancestry.
The author was notified; no implementation correction is part of this bundle.

## Scope and provenance

## T-1989 follow-up: terminal tag with an ordinary internal space

Public #970 comment 7782281455 records the minimized discrepancy: native
v3.0.17 accepts `tag:'tamarillo extra` at a continued rule's terminal physical
record and Rust at the measured pre-fix SHA rejected it as an invalid action
list. The repaired PEG recovery now treats ordinary ASCII space as tag text,
while retaining the literal outer double quote and the physical EOF/LF/CRLF
ending. It remains restricted to the final unclosed ordinary `tag:`; it does
not alter general action parsing or terminal message recovery. The allowed
space evidence is ASCII U+0020; tabs, controls, percent and backslash remain
excluded. Follow-up T-2006 paired observation (public PR #985 comment
7783054108) found native v3.0.17 accepts colon punctuation in terminal tags.
The generated label rule therefore admits colon and ordinary punctuation after
the opening quote; comma is label text there, while commas preceding complete
adjacent tag actions remain separators. Percent/macro-like text, apostrophe,
backslash, tabs and controls remain rejected. This bounded matrix is not a full
grammar claim. New pre-fix replay is not claimed; see the full public comment
for the raw measured difference and reproduction recipe.

T-2006 regressions exercise compound punctuation, multiple separators, comma
inside a label, complete preceding fields/adjacent tags and malformed controls.
No unsafe objects changed or were indirectly affected.

The regression also exercises preceding `msg:'Thursday'`, duplicate ordered
`quince` tags, matched/fresh nonmatched transactions, and all three physical
endings. `space-replay/` contains shared source-built native/Rust observations,
identical physical input paths, commands, versions and raw ordered outputs.
Both accepted all six (the exact public minimized case plus a preceding-message/duplicate-tag variant at EOF/LF/CRLF) and retained message `Thursday` and ordered tags
`quince`, `quince`, `tamarillo extra"` (with physical ending bytes retained).
The pre-fix observation is the cited public #970 report; no new pre-fix
execution is claimed. This is finite scoped evidence, not broad grammar parity.

## T-2006 后续：标签内普通标点

公开 PR #985 评论 7783054108 记录了原版 v3.0.17 接受末尾标签冒号、Rust 拒绝的
实测差异。标签开引号后的 `:` 和普通标点现按标签文本处理；标签内逗号为文本，
完整相邻标签动作之间逗号仍为分隔符。百分号、单引号、反斜杠、制表符和控制字符
继续拒绝。回归覆盖复合分隔符、相邻完整动作及错误控制，范围有限，并非完整语法
兼容性声明；本次未声称有新的修复前运行。§6.4：无受影响 unsafe 对象。

## T-1989 后续：末尾标签中的普通空格

公开 #970 评论 7782281455 记录了最小差异：原版 v3.0.17 接受续行规则物理末行的
`tag:'tamarillo extra`，而测量时的修复前 Rust 版本以无效动作列表拒绝。修复后的
PEG 恢复仅将普通 ASCII 空格视为标签文本，同时保留字面外层双引号及 EOF/LF/CRLF
物理结尾。范围仍限于最后一个未闭合普通 `tag:`，不改变一般动作解析或末尾消息
恢复。允许空格证据为 ASCII U+0020；制表符、控制字符、百分号、冒号和反斜杠仍
不属于此恢复语法。

永久回归还覆盖前置 `msg:'Thursday'`、按顺序保留的重复 `quince` 标签、匹配与全新
未匹配事务，以及三种物理结尾。`space-replay/` 保存共享的原版/Rust 源码构建对照，
相同物理输入路径、命令、版本和原始有序输出。两端均接受三种输入，并保留
`Thursday` 消息及有序标签 `quince`、`quince`、`tamarillo extra"`（含物理结尾字节）。
修复前结果来自所引用的公开 #970 报告；此处不声称重新执行修复前版本。该有限证据
仅覆盖所述范围，不代表广泛语法兼容。

Public #937 discussion was read to its end (16 entries, next_offset=null);
the entire comment and its final C++/Rust clients are retained in
provenance/public-7780515251.md. Public #970 review 6377655380 requested the actual
paired post-fix evidence. Public read_pr confirmed the exact measured head.
Additional T-1869 checkout was verified at
6e32e47781a5f2d630a71410ad3d7dc028dd930f; it was NOT a measured Rust endpoint.

Native source is exactly the inspected final public C++ client. Rust source is
the inspected final public Rust client, with additional static hex output and
Unknown-ID 99999 label readback; no engine internals or intervention queries.
Both were compiled afresh. No archived programs or scripts were executed.
No prototype patch was applied. No production source edits, instrumentation,
active policies, traffic, real fixtures/corpus, security or vulnerability tests.

51 initial cases:
- 12 direct: LF/CRLF continuation x EOF/LF/CRLF final ending x closed/unclosed.
  One is the exact public original; remaining cases are reconstructed variations.
- 27 nested Include: child/middle/root EOF/LF/CRLF combinations.
- 6 prior-sibling: preceding Include LF/CRLF x final Include EOF/LF/CRLF, child EOF;
  duplicate complete apple tags before the unclosed final tag.
- 3 complete duplicate-tag direct controls.
- 3 prior terminal-message controls (chosen ordinary basket label; not archived
  original feijoa fixture).
Two supplemental direct-prefix minimizations were then executed using the SAME
already freshly built clients, without recompiling unchanged sources.

Each accepted ruleset is reused for fresh PATCH, POST, PATCH, GET transactions,
with identical synthetic request/response API inputs and six ordered phase calls.
The prior sibling case has a POST-only pear rule; all other POST/GET observations
are empty. The native URI method call order matches the Rust request.
Cumulative message snapshots are not counted as newly emitted messages.
No normalization of deterministic label bytes/order is applied. Native rc=1 and
Rust Ok(Continue) are explicitly mapped successful phase results, not text-equal.

## Reproduce from inspected source

Prerequisites: Appendix A image/tools and installed unmodified local v3.0.17;
a Git checkout containing both measured SHAs. No production edits required.
Extract this source-only bundle anywhere, then:
    CHECKOUT=/path/to/checkout-at-6b512c948d355bd25a258a48ea057a4b70988f99 bash replay.sh

commands.sh verifies exact git HEAD, archives head and base into fresh temporary
directories, adds only the scratch example client there, creates unique clean
target directories, builds both using locked dependencies and -D warnings, builds
the native client with installed pkg-config, and executes both on the same files.
supplement.sh reuses those compiled clients for the two direct controls.
src/validate.py checks raw ordered results and independent known answers.
The replay overwrites generated manifests/results for its extraction path;
preserve a copy of original raw data if replaying. SHA256SUMS validates the
original bundle, not regenerated output.

Actual commands executed in this measurement, in order:
    bash /tmp/t1943-pair/commands.sh
    bash /tmp/t1943-pair/supplement.sh
    python3 /tmp/t1943-pair/src/validate.py > raw/validation.stdout 2> raw/validation.stderr

## Separate checks / limitations

Native client build: passed (g++ -std=c++17, pkg-config flags, local rpath).
Native execution: passed at v3.0.17 runtime, including supplement.
Rust head client+library build: passed (-D warnings, --locked, fresh target).
Rust base client+library build: passed (same flags, separate fresh target).
Rust head/base execution: passed as measurement processes; recorded rejected
loads are compatibility differences, not crashes or skipped successful tests.
Input integrity and known-answer validator: passed.
Cargo tests, workspace build, Clippy, formatting, coverage, official suites,
unsafe validation, and fresh dependency-advisory evaluation were not performed
by this supplemental assignment. No dependencies or production code changed.

No comparison of audit/error sinks, native static compiled-label getters,
interventions/status, captures, persistent state, timing, nonempty bodies,
following-rule/following-comment swallowing, unusual labels, active policies,
or full native grammar. Native host logger is intentionally silent; retained
public rule messages are observed. No claim to resolve all prior #937 gaps.
Only explicitly selected versions, source/archive/header/library hashes, build
settings and reproduction paths are collected. No environment dump or binaries.

## T-2048 after-fix paired physical-file evidence

The exact published public counterexample (full comment 7790903618, retrieved
from PR #1002 discussion through `next_offset=null`) was run after fix at
`bb71ba6346c4a7f243e289f1ec73b334f26a935a`. See
[`paired-after-fix/README.md`](paired-after-fix/README.md) for reproducible
source, shared physical fixtures/manifest, source-build commands, versions,
raw ordered Rust/native observations and explicit limitations. The fixtures
reconstruct both original-after and minimal-after. Both clients accept both and
retain `hazel"\t` (hex `68617a656c2209`); the exact paired ordered projections
are equal. 17/19 configurations agree; the two exceptions below remain open
observations and are not native rejection controls.

Two additional load differences were observed and deliberately kept distinct:

1. `open-no-outer.conf`: omitting the final outer double quote is accepted by
   native (retaining `hazel`) but rejected by Rust.
2. `bad-after-text.conf`: appending `\tfruit` after the final quote is accepted
   by native (retaining `hazel"\tfruit`) but rejected by Rust.

The participating measurement did not establish either observation's
introduction history; neither is evidence against the specifically fixed
closed-action horizontal-padding case. Both remain unresolved and must not be
silently classified as negative controls or claimed repaired. No gap closure is
asserted here.

## T-2048 修复后的双端物理文件证据

公开反例原文（PR #1002 评论 7790903618；已通过 `next_offset=null` 完整
读取）在修复提交
`bb71ba6346c4a7f243e289f1ec73b334f26a935a` 上完成配对复现。可复现源码、共享
物理规则文件和清单、源码构建命令、版本、Rust/native 原始有序观测及限制见
[`paired-after-fix/README.zh-CN.md`](paired-after-fix/README.zh-CN.md)。原始
original-after 与 minimal-after 均被两端接受，且保留 `hazel"\t`（十六进制
`68617a656c2209`）；有序配对投影一致。19 项中 17 项一致，以下两项仍是未决
差异，并非 native 拒绝控制：

1. `open-no-outer.conf`：缺少末尾外层双引号；native 接受并保留 `hazel`，Rust
   拒绝。
2. `bad-after-text.conf`：末尾引号后追加 `\tfruit`；native 接受并保留
   `hazel"\tfruit`，Rust 拒绝。

本次参与式测量未确定这两种现象的引入历史；它们不否定闭合动作字段后水平空白
这一特定修复。两项均保持未解决，不得作为负向控制或宣称已修复。本记录不表示
Gap 已关闭。
