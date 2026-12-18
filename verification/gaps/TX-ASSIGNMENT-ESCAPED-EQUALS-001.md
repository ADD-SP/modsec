# TX-ASSIGNMENT-ESCAPED-EQUALS-001 — escaped ordinary RHS admission

- **Category / 类别:** missing capability / 功能缺失.
- **Status / 状态:** author repair complete for the recorded ordinary scope; independent confirmation pending / 已完成记录范围内的作者修复，待独立复验。
- **Found at / 发现版本:** `cf2d72fee038c890248eb7a83ab5e509c3816959` (T-2497).
- **Scope / 范围:** local ordinary TX fruit label assignment in SecAction or standalone SecRule, using public APIs and no rule chains / 本地普通 TX 水果标签赋值，公共接口，无规则链。

## Minimum physical input / 最小物理输入

```apache
SecRuleEngine On
SecAction "id:249701,phase:1,pass,nolog,setvar:'TX.trace=lychee\=rambutan'"
SecRule REQUEST_METHOD "@streq GET" "id:249702,phase:1,pass,log,msg:readback,logdata:'[%{TX.trace}]'"
```

Native 3.0.17 accepts the rule and preserves **both** the backslash and equals in TX.trace and later logdata: `lychee\=rambutan`. Rust returns a typed load error containing `unquoted equals in ordinary TX setvar literal value`; no transaction can be created. The same difference occurs with an ordinary GET SecRule assignment instead of SecAction. / 原生接受并在 TX.trace 及后续 logdata 中保留反斜杠与等号；Rust 返回带类型的加载错误，无法创建事务。以普通 GET SecRule 赋值替换 SecAction 时亦存在同样差异。

The unchanged helper `compile.rs::ordinary_tx_literal_has_extra_equals` rejects every RHS equals, including this native-admitted escaped spelling. Reading released source `src/parser/seclang-scanner.ll` lines 461–462 and 744–759 shows distinct free-text escape alternatives; this does not justify admitting **unescaped** second equals or every escape shape. No production fix is included. / 未修改的辅助函数拒绝所有 RHS 等号，包括此原生接受的转义形式。官方发布词法源码有独立转义分支；这不说明应接受未转义第二等号或所有转义形式。本次不含生产修复。

## Evidence / 证据

Full paired bundle, commands, environment, exact source version and raw results: artifact `8110069a-8b91-47a7-b51b-37e4d256d633`, SHA-256 `942705e450279c4d930d5f5e136af60f65f9c86e6e9742acf229cd0465baa555`. `fixtures/action-escaped-extra.conf` and `fixtures/rule-escaped-extra.conf` are the complete measured fixtures, with the additional seed and phase 3/5 readers retained. Each native fixture reuses a loaded ruleset for GET/POST/GET, with all five phase returns 1, no intervention, host TX readback and ordered later logs; fresh repeats are stable. Rust rejects both. Their six native transaction observations are excluded from the 24 agreeing paired transactions. / 材料含全部配对程序、命令、环境、精确源码版本及原始输出。实测完整夹具另含种子与第三/第五阶段读取规则。每个原生夹具复用规则集运行三个独立事务，五阶段返回 1、无干预，读取与有序日志在重复运行中稳定；Rust 均拒绝。其六个原生事务不计入二十四个一致配对事务。

Reproduce with the bundle README commands: compile native public client with `c++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o native`; build external Rust client with `cargo build --offline --locked --manifest-path client/Cargo.toml`; run `python3 generate.py; python3 run.py; python3 assert_results.py`. The assertion script intentionally retains this known difference, not a conformance pass. Appendix A archive hash and native runtime both match. / 按材料说明复现。断言程序明确保留该已知差异，不将其标为兼容通过。源码包哈希及原生运行时均符合附录 A。

Related: [TX-ASSIGNMENT-EXTRA-EQUALS-001](TX-ASSIGNMENT-EXTRA-EQUALS-001.md). This is **not** asserted to be the exact unavailable initial fixture in #1186 comment 7816780056. No introduction/regression attribution. No official input, chain, general escaping, default/update action, audit serialization, random acceptance or safety claim. / 关联未转义等号记录，但不声称是公开评论中无法取得的精确初始夹具。不归因引入版本或回归，不涵盖官方输入、链、通用转义、默认/更新动作、审计序列化、随机验收或安全结论。


## Scoped repair / 限定修复

T-2497 now admits native-compatible escaped equals **within literal text**, including one or three backslashes before an equals, two separated escaped equals, a terminal escaped equals, and macro expansion followed by literal text containing an escaped equals. The existing `peg` action grammar recognizes the native free-text escape token shape, with a non-backslash prefix and pairs of backslashes followed by the final backslash/equals. Macro tokens stay separate: a macro closing brace cannot serve as that prefix. Both the backslashes and equals remain unchanged in runtime values. The shared TX validator is reused in ordinary actions, defaults and action updates; terminal escaped equals are no longer misclassified as empty TX values. No dependency or runtime action semantics changed. / 修复接受字面文本内部原生兼容的转义等号，包括一条/三条反斜杠、两个分离的转义等号、末尾转义等号及宏后字面文本内的转义等号。沿用现有 peg 生成器，按原生自由文本转义形状识别；宏令牌单独处理，其右花括号不能充当前缀。运行时原样保留字节。普通动作、默认值及动作更新复用验证；末尾转义等号不再误判为空 TX 值。未改依赖或运行时动作语义。

Permanent regressions are grouped in `ordinary_macro_setvars::ordinary_setvar::setvar_assignment_equals`: normal literal/macro-text/terminal cases, whole-argument quoted and bare forms, SecAction/SecRule, all five phases, later logdata, fresh GET/POST/GET, defaults and action updates. Existing unescaped, quoted-RHS and physical-fixture rejection assertions remain unchanged; even-backslash and macro-adjacent error cases are added. / 永久回归仍在现有分组内，覆盖普通文本、宏后文本、末尾、带引号/裸形式、两种规则、五阶段、日志、独立事务、默认值与更新。既有未转义及物理夹具拒绝断言未变，另加偶数反斜杠与宏邻接错误例。

**Residual boundary:** `setvar:TX.trace=\=lychee` is accepted by native, but TX.trace is absent in the measured public readback; Rust still rejects. This is not the repaired interior-literal shape. Its exact fixture and output are retained in the repair evidence, without inferring the native destination key or runtime semantics. This record must remain open for that scope and must not be marked completely closed by this PR. / **残余边界：** 原生接受 RHS 起始转义等号，但测得 TX.trace 缺失；Rust 仍拒绝。此非已修复的内部字面形状。保留精确输入及输出，不推断原生目标键或执行语义。本记录因此必须保持开放，不得由此 PR 完全关闭。

§6.4 direct and indirect inventory: changes are safe Rust generated-grammar admission and TX compile validation, plus safe integration regressions. Runtime TX bytes are already arbitrary byte strings; no FFI wrapper, unsafe function/block/impl, safety contract, generic bound, lifetime or dependency invariant changes. Later TX/log macro readback remains through existing safe byte APIs. No §6.4 object is affected; this is an applicability inventory, not a Safety verdict. / 直接及间接影响仅为安全 Rust 的生成式语法准入、TX 编译验证及安全测试。运行时 TX 已支持字节串；不改变 FFI、unsafe、安全契约、泛型约束、生命周期或依赖不变量。后续读取沿用安全字节接口。无受影响专项对象；这仅为适用性清单，非 Safety 结论。

Repair evidence on exact source `6ec8ea0687856969854f09010307d97c37ce9582`: artifact `6cf3d0f7-146b-44da-93ed-a3419e0c1608`, SHA-256 `e07f690b4a7d9b5ffffb30c89ab42fe3ad9c509cfe8498d38e7deb4deb90b2ef`. **27/28** full physical-fixture projections agree in two runs: ten common rejections, seventeen common admissions with **51 paired GET/POST/GET transaction observations**, five phase snapshots each, ordered retained rule IDs/messages/logdata, and stable repeated stdout. The sole remaining difference is the separately recorded leading-RHS boundary; its three native observations are excluded from agreement. This is author functional evidence, not independent verification. `cargo test --locked -p modsec --test ordinary_macro_setvars` passed **84 tests**, including all eleven equals regressions. Clean locked final-head build, §2.1, grammar regressions, Clippy and nightly format results are reported separately in the PR. / 修复材料绑定精确源码版本，二十八个完整夹具投影中二十七个在两轮运行中一致：十个共同拒绝、十七个共同接受，五十一个独立配对事务各有五阶段快照及有序日志，重复 stdout 稳定。唯一差异为单列的起始 RHS 边界，其三个原生事务不计一致。此为作者功能证据，非独立复验。分组回归通过八十四项，其中十一项等号回归。最终头版本构建与质量门禁另在 PR 报告。


## T-2661 leading destination framing repair (2026-12-18)

Fresh bounded public native/Rust confirmation used baseline `ef6e9b41b427c1f2c9091473ac29f71cad4be730`. The ordinary minimum is:

```apache
SecRuleEngine On
SecAction "id:266101,phase:1,pass,nolog,setvar:TX.trace=\=lychee"
SecRule REQUEST_METHOD "@streq GET" "id:266102,phase:3,pass,log,msg:readback,logdata:'[%{TX.trace}]'"
```

Native accepts and public collection readback finds **literal destination `trace=\=lychee`, value `1`**; `trace` itself is absent and the later logdata is `[]`. Baseline Rust rejects with `unquoted equals in ordinary TX setvar literal value`. The Appendix A archive hash matches; all 566 present released C/C++/parser source files match archive bytes, installed and source-build library hashes match, and runtime/pkg-config identify 3.0.17. No instrumentation or native changes.

Root cause is destination framing, not leading RHS unescaping: native uses the free-text escape alternatives while lexing the destination too. The first equals anchors the following backslash/equals token, so longest-match destination scanning consumes both equals. With no real operation left this is a set-to-one action; with a later operation it assigns to the extended destination. A shared generated PEG operation-boundary parser now drives ordinary TX compile validation, execution, and literal-identifier observer selection. Registered RHS providers and existing GLOBAL-to-TX dispatch classify the same real separator. Rule-only key normalization preserves admitted escaped-equals names; strict host state API name validation is unchanged. Destination macros expand at execution time, including set-to-one. Quoted destinations ending at a macro without an operation preserve native rejection rather than silently admitting a different quote frame. Defaults and action updates use the same checks. No special rule IDs, labels or fixture paths occur in production handling.

Permanent regressions remain grouped in `ordinary_macro_setvars::ordinary_setvar::setvar_assignment_equals`, with normal/boundary/error cases, exact minimum, one/three backslashes, terminal/repeated escape, later real assignment, macro destination/value, quoted/bare operands, both statement contexts, five phases, later logdata and independent GET/POST/GET transactions. A seeded-name observer regression ensures no stale identifier-assignment event is manufactured. Generated grammar unit regressions cover separator and terminal-macro boundaries. Existing rejection and interior-escape assertions are retained.

At checked source `517cca6935f3c570b2fdc002515ad2e7978e4dd4`, **58/58** complete physical-fixture projections agree in two fresh runs: 36 admissions / **108 paired transactions**, five snapshots each, and 22 common rejections. The comparison includes defaults/update controls. The preserved initial failure and repaired minimum use public APIs. Evidence artifact and final check results are recorded below and in the PR. This is author evidence only: **independent confirmation remains pending**, so the gap is not closed. Historical earlier residual statements above describe their measured versions and are superseded only within this newly measured scope. No attribution of introduction/regression. No claim for chains, other namespaces, general target escaping, numeric SecAction framing (#1277), audit serialization, official suites, random acceptance or safety.

§6.4 applicability inventory for this repair: safe generated action grammar, compile framing, transaction-state string/key handling, and existing literal-observer selection; tests use safe public APIs. No new/changed or indirectly affected unsafe function/method/block/impl, FFI wrapper, safety contract, generic bound, lifetime or dependency invariant. Existing arbitrary byte values and safe owned key storage already support these values; escaped key strings do not change any FFI call or its guarantees. No dependency/lock changes. No §6.4 object identified; this inventory is not a Safety verdict. Exact final-head applicability is posted in the PR.

T-2661 reproducibility bundle: artifact `961d3bd1-f2b8-41e5-856b-e3948f79a285`, SHA-256 `9364f25362dfb17b80e67973b06bebcd1d380b6d799d0690c36139c869d3acb8`. Includes exact generated physical inputs, both public clients, raw twice-repeated outputs, minimum baseline/repaired evidence, comparison projection and commands, source/library provenance, and separate check logs. No binaries or prior suite archives.

Checks on the final production/test tree (checked source `517cca6935f3c570b2fdc002515ad2e7978e4dd4`; subsequent edits only refine this evidence record):

- Genuinely clean `clean=true` container, no preheat/shared sccache: `cargo build -p modsec --lib --locked -v` passed. Stable production rustc invocation retains inherited `-D warnings`.
- `cargo test -p modsec --lib --locked action_list::`: 13 passed; `state::`: 19 passed; `method_fact_observation_preserves_the_phase_one_example_across_transactions`: 1 passed (§2.1).
- `cargo test -p modsec --test ordinary_macro_setvars --locked`: 111 passed, including 16 equals regressions. `--test default_action_groups --test phase1`: 56 passed/2 existing CRS-dependent ignored, and 113 passed respectively.
- `cargo test -p modsec --test extension_regressions --locked registered_variable_logdata`: 29 passed; `observer_tx_assignment`: 13 passed. `cargo test -p modsec --test collection_state --locked global_regressions`: 37 passed. These protect shared provider, observer and GLOBAL-to-TX paths; no broader GLOBAL compatibility claim.
- `cargo clippy -p modsec --all-targets --locked -- -D warnings`: passed; `cargo +nightly fmt --all -- --check`: passed. No dependencies changed.

Earlier development formatting differences and observer-test compile/stale-event failures were fixed and affected checks rerun; raw logs remain in the bundle. Checks and paired functional evidence are not independent verification. Existing CRS-dependent ignores were not changed or claimed as executed. No broad workspace or official-suite run was needed/claimed for this bounded increment.

## T-2690 signed-looking literal destination follow-up

[TX-LITERAL-SIGNED-SUFFIX-001](TX-LITERAL-SIGNED-SUFFIX-001.md) records a fresh post-#1283 runtime counterexample: `TX.sprig=\=+2` frames correctly as a literal destination, but the rule-only name normalizer rejected its plus sign. The separate repair extends safe rule-name acceptance without changing operation framing or strict host APIs. The linked record preserves bounded public native/Rust evidence, lifecycle/action-continuation regressions and explicit limitations. Author repair is not independent confirmation; neither record is closed by this follow-up.
