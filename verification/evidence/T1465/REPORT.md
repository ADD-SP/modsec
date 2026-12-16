# T1465 author-side paired measurement (not independent verification)

## Scope and versions
Measured 2026-12-16 in scratch container, original installed ModSecurity v3.0.17 public C++17 API vs Rust:
- PR fix measured source: `f8b8932cef3cde2380f6eabd9f337f60e8b68e76` (exact archived source revision). The reproduction accepts an explicit head SHA. Earlier T1465 implementation baseline d1135f47921756271f58bcf2b6999e2dcf8f48c3 is historical only
- actual task base/parent 38e515487ca4b04ef35558963c9e7b8d142b89e1
- The measured fix SHA is the implementation checkpoint whose parent is `76447ef602e6e86bfbed9c6cad6640c03d6bd242`; it contains the PR's then-current implementation, including the earlier keyed-value behavior, and not the later evidence-only commits `3bacdca5` and `bd66984`. The measured base is the task parent above (merge of #771). These measurements do not cover subsequent changes on the moving default branch.
No repository edits, instrumentation, external traffic or sensitive names. The native processConnection/processURI calls merely populate a local synthetic transaction. Sources originally copied from verification/evidence/T1435 at head; native.cpp and rust.rs are unchanged ordinary clients. Native retained messages are read via public tx.m_rulesMessages, m_rule.m_ruleId, m_message, m_data. processURI receives URI, method, version in that order.

## Inputs and configurations
Both clients receive precisely the same physical fixture and input path:
- Original: /tmp/T1465/shared.conf and /tmp/T1465/inputs.tsv
- Reduced keyed/TX: /tmp/T1465/keyed.conf and /tmp/T1465/inputs.tsv
10 transactions in recorded order: duplicate mixed spellings both orders, reverse values, missing, each unique spelling, empty value, unrelated name, fresh unique. Request headers and response headers use the identical input sequence, phases 1 and 3. Each transaction is new; rules are loaded once per process.
The original fixture preserves adjacent bare-name controls unchanged; do not treat their mismatches as keyed scalar regressions.
Reduced fixture has all four keyed families in their relevant phases; direct msg retains candidate and interpolated scalar, logdata retains MATCHED_VAR_NAME, setvar retains both candidate and name, and later TX rules read each. Request TX names are also read in phase 3. Missing/unrelated cases yield no direct-match or later reader messages but scalar SecAction logs empty text.

## Actual outcomes
Original: 792 retained MSG snapshot rows per engine (phase 3 repeats earlier messages).
- base vs native: 116 differences
- PR fix head vs native: 52 differences
- direct value-family name rows 112,312,332 now agree at head.
- At the historical base, direct names-family rows 102,302,322 disagree; at the measured fix SHA they agree. The actual fix-SHA original-fixture differences are ids 103,113,303,313,323,333 only: the adjacent bare-name controls (103,303,323) and existing value-family behavior (113,313,333). The keyed fixture’s only fix-SHA differences are 4011,4012,4014.
Reduced keyed/TX: 220 retained snapshot rows per engine.
- base vs native: 120 differences
- PR fix head vs native: 20 differences
The total includes repeated phase snapshots, not independent test counts. The current-head original fixture’s remaining differences are unrelated unkeyed controls and pre-existing candidate-value behavior. In the keyed fixture, all direct request/response names-family rows (ids 4000 and 4020, including unique and duplicate/reverse cases) agree with native; the 20 differences are later request TX candidate replay (ids 4011/4012/4014), not direct names selectors. Historical T1465 baseline results are not evidence for this fix.
All native phase returns are 1 and interventions inactive/status 200/non-disruptive; all Rust phase outcomes Continue. analyze.py asserts these and fresh/unique identity and missing/unrelated direct nonmatches.

Exact head examples (AB = X-Fruit-Stand=apple then x-Fruit-Stand=pear):
- Native request values id4010 msg candidate=apple;scalar=pear, data name=REQUEST_HEADERS:X-Fruit-Stand. Head equals native.
- Native response values id4030 msg candidate=apple;scalar=pear, data name=RESPONSE_HEADERS:X-Fruit-Stand. Head equals native.
- Native request names id4000 msg candidate=X-Fruit-Stand;scalar=x-Fruit-Stand, data name=REQUEST_HEADERS_NAMES:X-Fruit-Stand.
  PR fix head same msg, data name=REQUEST_HEADERS_NAMES:X-Fruit-Stand (native agreement).
- Native response names id4020 same candidate/scalar with data name=RESPONSE_HEADERS_NAMES:X-Fruit-Stand.
  PR fix head data name=RESPONSE_HEADERS_NAMES:X-Fruit-Stand (native agreement).
- Native later request value-family TX reader id4011 name REQUEST_HEADERS:X-Fruit-Stand and id4012 value apple.
  Head later name REQUEST_HEADERS:x-Fruit-Stand and value pear.
This TX first-vs-last discrepancy already exists at base; it is not newly introduced by the spelling fix. Native retained direct message observes the first successful candidate while Rust setvar ultimately retains the last candidate for duplicate value-family targets. Do not fold this into a bare-name traversal or scalar-priority change.
Names-family TX value and name readers agree with the direct native observation in this keyed fixture.
Unique only_A: native and PR fix head id4000 data name=REQUEST_HEADERS_NAMES:X-Fruit-Stand; candidate and scalar also agree. The response equivalent agrees as well. The same direct-name agreement holds in duplicate AB and reversed BA sequences.
BA reverses first direct candidate to pear / x-Fruit-Stand while interpolated scalar becomes apple / X-Fruit-Stand. Raw sources/outcomes retain reverse-values and empty-value cases too.

## Reproduction and evidence
Run `bash verification/evidence/T1465/reproduce.sh /workspace <FULL_PR_HEAD_SHA>` from the repository. It archives the comparison parent and supplied exact PR source SHA to scratch directories (does not modify repository), compiles C++17 once, builds both Rust revisions with --locked, compiles unchanged Rust client, executes both physical fixtures and analyzes raw results.
Original actually executed build steps: c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o native; cargo build -p modsec --lib --locked; rustc --edition=2024 rust.rs --extern modsec=target/debug/libmodsec.rlib with dependency paths from target/debug build out directories and deps. Build logs retained for base/head; all completed successfully. Initial dependency-path discovery used an incorrect flat deps glob; corrected to Cargo-produced libmodsec.rlib and build/out paths before client compilation. Initial reduced-fixture generation had a Python quoting error, corrected before any final measurements; raw final outputs are successful loads (18 reduced rules).
No cargo test, Clippy or formatting command was run: assignment is measurement only, not implementation or review. Build is not claimed as those checks.
analyze.py, summary.json, *.differences.json, *.decoded.tsv and *.raw preserve all observations. Raw MSG fields are lossless UTF-8 byte hex, no normalization; all synthetic labels are ASCII.
environment.txt includes toolchain, pkg-config, runtime version, reference release tar hash and linked reference components. source-license-advisory.txt records unchanged lockfile scope, local Apache-2.0 license/source and existing published advisory metadata only. No dependency additions or upgrades. No exploit or advisory behavior tested; no production libmodsecurity linkage.
C++ and Rust binaries used for the measurement are archived, in addition to executable reproduction commands and complete sources. Dynamic-library/toolchain environment is still required.
Limitations: finite synthetic scope, phases 1/3 only, no body/logging processing, no complete compatibility claim; final findings apply only to exact listed revisions. These are author-side findings, not an independent approval. No GitHub review or publication was performed.

## 中文摘要
这是参与设计人员的作者侧实测，不是独立复验。本次测量的 PR 修复源码为 `f8b8932cef3cde2380f6eabd9f337f60e8b68e76`，重现脚本显式接收完整源码 SHA。旧 T1465 实现提交的测量不能证明 PR #793 修复。使用未修改的本地 v3.0.17 C++17 公共接口与指定 Rust 提交及实际任务父提交，对同一物理规则文件和输入文件执行离线水果标签事务，没有修改仓库或原版代码、没有插桩或网络流量。
原 T1435 规则每端保留 792 条消息快照，任务父提交差异 116 条，测量修复 SHA `f8b8932cef3cde2380f6eabd9f337f60e8b68e76` 差异 52 条。名称规则 102、302、322 是历史父提交的差异，不是修复 SHA 的差异；修复 SHA 实际剩余 ID 仅为 103、113、303、313、323、333，分别属于相邻无键控控制（103、303、323）及既有值族行为（113、313、333）。修复测量 SHA 的父提交为 `76447ef602e6e86bfbed9c6cad6640c03d6bd242`；它包含当时 PR 实现及此前键控值行为，不包含后续仅证据变更 `3bacdca5`、`bd66984`。任务父提交为 #771 合并提交 `38e515487ca4b04ef35558963c9e7b8d142b89e1`。本报告不覆盖其后移动的默认分支。
缩减的 keyed/TX 规则每端 220 条快照，父提交差异 120 条，PR 修复头差异 20 条。请求/响应直接名称集合规则（含重复、反向、唯一输入）均与原版一致；剩余差异为后续请求 TX 候选重放（规则 4011/4012/4014），并非直接名称选择器。重复值集合的后续 TX 读取还显示父提交已存在的首个/最后候选差异：原版保存 apple 和 REQUEST_HEADERS:X-Fruit-Stand，而 Rust 最终保存 pear 和 REQUEST_HEADERS:x-Fruit-Stand；不要把它归为此次大小写修复引入的回归，也不要改变插值标量优先级。唯一输入以及 AB/BA 重复顺序均实测直接名称与原版一致。
完整源码、配置、输入、原始十六进制消息、解码结果、差异、环境、构建日志和重现脚本均保留。全部阶段正常继续，原版无干预；唯一输入与后续新事务结果一致。没有执行测试套件、Clippy 或格式检查，也没有宣称完整兼容或独立审查通过。结论只适用于列出的精确提交与有限合成范围。

Reproduction script was then actually executed end-to-end with /tmp/T1465/reproduce.sh /workspace, exit 0. Archived clean-source builds of both revisions, both clients and analysis all succeeded and reproduced counts above; reproduction.log and separate reproduce-*.log files retained.
