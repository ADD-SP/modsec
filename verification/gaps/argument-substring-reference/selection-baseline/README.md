---
id: ARGUMENT-SUBSTRING-SELECTION-EXPECTATION-001
category: verification-fault
status: fixed-pending-independent-reverification
task: T-2626
found_at: 0716afcbc3dc5cb1936efbfbb19b07579fb02b2f
regression: crates/modsec/tests/message_logging/argument_substring.rs
---

# Garden selection baseline repair

## English

Public #1262 review 6402332720 and comment 7825022319 report the selected
`argument_substring::ordinary_garden_multiple_and_lowercase_references` failure
at `74714e10bf067f24efd3fb364777d8e05226130b`. `before.out` reproduces precisely
that failure at assigned current-main fork
`0716afcbc3dc5cb1936efbfbb19b07579fb02b2f` (1 selected, 0 passed, 1 failed).
Actual `ARGS:label=ripeguava` already equals unmodified official 3.0.17; only the
old Rust expectation `ARGS:bed=guava` is stale. The original input is retained
as `before-cases.tsv`, not retroactively edited in historical receipts.

Root cause: #1253 intentionally protected its measured pre-existing singular
selection difference while adding multiple/lowercase reason metadata. #1254
then fixed ordinary bare query singular context to the final successful member
in first-seen source-name group order. Its production projection at
`evaluate::bare_query_context_indices` / `ordinary_bare_query_rule` now selects
label's last guava value for the original bed-before-label query. This is the
same root cause as BARE-ARGS-SINGULAR-001 and BARE-ARGS-GROUP-EFFECTS-001, not a
new engine defect. ARGUMENT-BARE-SUBSTRING-SELECTION-001 from #1253 is a linked
witness, not another production fix. Do not close those semantic records here:
independent integrated confirmation remains pending. No adjacent keyed,
pattern, capture or scheduling changes are made.

Correction: change only the bare_multiple Rust-selected expectation; remove its
native-equality exception so every matched fixture asserts equality. All
reference/order/span/subject/transform/identity/host-reason assertions remain.
Add `bare_reversed_groups`: label-before-bed with interleaved repeated label
values must select bed, **not** the last physical hit (label). It distinguishes
source-group semantics from blindly choosing a last value. Both cases retain
multiple physical references unchanged. The unchanged 13 original cases plus
this variant give 14 fixtures / 28 fresh labelled transactions. Missing, empty
and parser-error paths and §2.1 are selected separately in check receipts.

Evidence reuse: `../multiple-lowercase/native-selection.out` is the existing
confirmed unmodified native measurement of all 13 original cases, two fresh
GET HTTP/1.1 transactions each with Host garden.example. The client and rules
have not changed; only the expected-output column changes (not read by native).
Do not repeat those still-applicable confirmed steps. `native-variant.out` is a
fresh measurement of only the added variant using the same unmodified native
public client. `versions.txt` binds client/receipt/lockfile hashes and allowlisted
versions; runtime reports ModSecurity v3.0.17. No instrumentation or native source
changes. `after.out` runs the whole selected Rust regression, including all
original subcases previously unreachable after the failing assertion.

`compare.py` checks every labelled ordinal, identical URI, native load success,
Continue/no intervention, reference sequence, delivered count and singular
logdata against both fixture columns and fresh Rust observations. Rust assertions
add retained/host equality, phase/rule association, repeat-call idempotence and
fresh transaction isolation. Native unique IDs/log prose are retained raw but
not normalized or compared; only case/ordinal associates transactions. No full
native log prose, audit/debug stream or broad compatibility claim. The comparator
is also checked against a deliberately wrong inert selected-value receipt; it
must reject it. This tool only validates these fixed ordinary observations,
not general engine compatibility.

Reproduction from repository root, inherited Cargo flags and locked dependencies:

```sh
cargo test -p modsec --locked --test message_logging argument_substring::ordinary_garden_multiple_and_lowercase_references -- --exact --nocapture
python3 verification/gaps/argument-substring-reference/selection-baseline/compare.py
# To measure only the new native case (no repeat of confirmed original cases):
tail -1 verification/gaps/argument-substring-reference/multiple-lowercase/cases.tsv > /tmp/t2626-variant.tsv
c++ -std=c++17 verification/gaps/argument-substring-reference/multiple-lowercase/native.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o /tmp/t2626-native
/tmp/t2626-native /tmp/t2626-variant.tsv
```

Build, selected normal/boundary/error/§2.1 checks, nightly fmt and affected-crate
all-target Clippy are recorded separately on the PR at its exact full head.
Initial fmt check found line wrapping in the new print; formatting was fixed
and the formatting check rerun. Affected exact-head build/checks use a fresh job
checkout; no broad test execution, security/detector checks, external traffic or
environment dump. This is only offline inert garden compatibility QA. No
production, public API, dependency or unsafe changes. §6.4 direct and indirect
inventory is empty: expectations/observations/docs do not alter FFI calls,
contracts, inputs, lifetimes, resource ownership, thread bounds or invariants.
This inventory is not a Safety finding. All fixes remain pending independent
review and integrated verification; author evidence does not close gaps.

## 中文

本次只修复普通花园用例的过时测试预期，不修改生产引擎。公开 #1262
审查与评论报告的失败已在指定主线分叉完整 SHA 上精确复现，原始输入和
失败输出分别保存在 before-cases.tsv、before.out。实际值
`ARGS:label=ripeguava` 已与未经修改的官方 3.0.17 一致。

#1253 添加多次命中及小写转换来源说明时，明确保留了当时的单值选择差异；
#1254 随后按首次出现的源名称分组顺序修复单值上下文，旧测试列未同步。
本次仅更新 bare_multiple 的 Rust 预期，取消该例的官方相等断言例外，
保留所有引用顺序、字节范围、转换、身份及宿主回调断言。新增名称分组
逆序变体：label 先出现且跨 bed 重复时最终应选择 bed，而非最后物理命中。
共 14 例、28 个独立事务，正常、边界、错误路径及 §2.1 另有精确选择检查。

原 13 例官方确认结果和未改动的公开客户端直接复用，避免重复执行；
仅新增变体重新测量官方。版本和哈希见 versions.txt，原始输出保留事务
标识但不比较非确定性标识和引擎措辞。比较器逐例校验 URI、加载、继续执行、
无干预、引用、消息数及单值日志，并以故意错误的无害输出验证拒绝能力。
Rust 额外断言宿主与保留原因一致、阶段与事务关联、重复调用和独立性。
命令见上文，构建、测试、格式和 Clippy 在 PR 分开记录。最初格式换行问题
已修正后单独复查。仅执行离线无害花园用例，不执行广泛或安全检测测试。

关联差异与 #1254 的 BARE-ARGS-SINGULAR-001 / BARE-ARGS-GROUP-EFFECTS-001
同根因，不重复新增产品修复。原 ARGUMENT-BARE-SUBSTRING-SELECTION-001
是关联见证；所有修复仍待独立集成复验，不在此关闭。无相邻选择器、模式、
捕获或调度范围扩张，也无生产、API、依赖、FFI、unsafe 或其间接不变量变化。
不宣称完整日志或广泛兼容性；§6.4 空影响清单不替代专项安全结论。
