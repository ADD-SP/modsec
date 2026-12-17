# T2067 before measurement / 修复前对照

Participating author-side evidence, NOT independent review or acceptance.
Subject: a03736baf8572108138f6b3c9c77edfce0a4b2e5.
Public source: ADD-SP/modsec PR #1005 comment 7791238434, read through
read_discussion to next_offset=null; full original body in public-comment.txt.
The original client sources and every fixture were inspected as untrusted text.
These clients are newly written legitimate public API consumers, not archived
executables. Fixtures are copied byte-for-byte from the published fenced blocks.
No production edits; only an example added in a disposable shared clone.
Primary /workspace remained clean. No intervention query, instrumentation,
traffic, policy suite, unsafe testing, real logs, or actual corpus.

## Rerun
Prerequisites: supplied kon-modsec image with installed unmodified v3.0.17,
Rust toolchain, C++ compiler and pkg-config. Make a disposable product checkout
at the subject SHA. Extract this archive and run:

    PRODUCT=/path/to/disposable/product bash /path/to/occurrence-before/rerun.sh

The script asserts product HEAD, builds both clients from source, and invokes
them with identical physical fixture paths in identical order. It adds the
Rust client only under crates/modsec/examples/occurrence_pair.rs in the clone.
The native executable is built outside the archive at /tmp/occurrence-native.
Normal locked Cargo, not offline; no dependencies or lockfile changed. Build
artifacts may be reused: not a cold-cache or independent clean-container claim.

Four accepted configurations x two ruleset generations x four transactions
= exactly 32 paired transactions. Both generations constructed before either
is used. Per generation inputs PUT /orchard, GET /orchard, PUT /basket,
PUT /orchard; phases 1,2,3,4,5 sequentially. Empty bodies, explicit headers,
connection values and response 200 input are in the clients. Invalid
phase:berry fifth configuration is rejected by both before any transaction.

## Results
32 transactions, 92 retained messages on EACH side. Ordered message ID,
label, data, phase and ordered tags agree. Native all 160 phase calls return
1; Rust all return Ok(Continue); these are recorded separately, not used
alone as compatibility evidence. No native HTTP intervention status queried.
Native m_isDisruptive=false and Rust status=None/decision recorded separately.
Supplied HTTP 200 is only an input.

20 origin differences, exactly the earlier public anomaly classes:
- grapefruit actual native actions-a.conf:4; Rust actions-b.conf:3 (8).
- persimmon successful chain starter native chain-a.conf:4;
  Rust chain-b.conf:2 (4).
- gooseberry actual ID 0 native anonymous.conf:4; Rust NONE (8).
Full per-generation/transaction/message keys in out/summary.json.
Native origin comes directly from the retained RuleMessage's own m_rule
getFileName/getLineNumber, NOT an ID-based association or inferred label.
No newly discovered anomaly in this scope. These were already reported at
b6fd5e... and the earlier 3d52f3... endpoint by the PUBLIC original report;
this study independently confirms their persistence at the T2067 base only.
It does not independently rerun those historical revisions or call them
regressions introduced by #1005.

Rust static enrolled_declarations correctly associates all 16 top-level
declarations to expected source line, label and chain size in both generations.
It retains no-msg declarations; enrolled_rules projection equals the new API
projection. Snapshots survive newer-generation creation and all transactions.
Concatenated originless Engine.load has absent static origins. Legacy ID
lookup is retained raw, not treated as occurrence identity.

Absence/state witnesses remain distinct: elderberry/damson witness the
no-msg identified action; currant witnesses the no-msg anonymous action.
Conditional PUT-only kumquat and chain negative cases prevent a simple zip
against the static list from being valid attribution. Both engines show
nectarine data=nectarine, phase-2 actions quince data=nectarine; chain
tangerine data=persimmon only for positive chain, empty on negatives.
The analyzer preserves origin mismatches, it does not count them as passes.

## Check ledger (subject SHA above)
- Native build: c++ -std=c++17 -Wall -Wextra client.cpp with pkg-config flags:
  passed; out/native-build.log.
- Rust client build: cargo build --locked -p modsec --example occurrence_pair:
  passed; out/rust-build.log.
- Paired execution/analysis: rerun.sh, compare.py: passed checks while retaining
  20 origin mismatches; all raw synthetic output in out/.
- Existing affected regression: cargo test --locked -p modsec --test rule_origin:
  16 passed, 0 filtered; out/test-rule-origin.log.
- Clippy: not run. Formatting: not run. Broad workspace tests: not run.
  No product edits; no claim for any unrun checks or coverage.

## Normalization and limitations
Only fixture-root prefix is conceptually removable for reproduction.
The analyzer currently compares the same physical full paths directly.
Generation, transaction and message ordinal, text/data and phase are preserved.
Rust transaction identity and native raw random unique-ID logs remain raw,
not collapsed; there is no assumed cross-engine transaction-ID equality.
Full raw native log() output is synthetic fixture output only.
Native metadata covers logged matches, not an all-declaration inventory.
No-msg execution is witnessed by subsequent state rules, not fabricated messages.
No Include, removal/receipt occurrence, thread/lifetime stress, extensions,
continuation line conventions or comprehensive compatibility claim.
No source instrumentation, unsafe changes or affected project-authored unsafe
objects in this evidence-only work. Native and Rust library unchanged.
versions.txt records allowlisted versions, lock/tar hashes and native license;
native-libraries.txt records linked library paths. No environment dump.

## 中文摘要
本证据属于作者侧，不是独立审查或验收。固定基线 a03736ba，使用重新编译的
两个合法公开 API 客户端，读取同一批物理水果夹具文件；两代规则集先建立，
再以相同顺序执行 32 个事务。双方各有 92 条保留消息，标识、消息、数据、
阶段及标签顺序一致。来源位置仍有 20 条差异：grapefruit 8 条、
persimmon 4 条、匿名 gooseberry 8 条；均为公开原报告已有现象，
本次没有新增异常。静态声明关联正确，但不能替代实际执行消息的来源关联。
未调用干预接口、未插桩、未发送流量、未更改产品，未进行安全测试。
复现命令、完整源码、夹具、原始合成输出和检查限制均保留。
