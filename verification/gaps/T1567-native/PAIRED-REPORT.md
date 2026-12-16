# T1567 initial Rust/public native pairing — participating designer evidence

2026-12-16 UTC, agent-3737. Target: **task workspace.base 5500bfd96500299f674d00ca514cbc9d8c4005fe**, not moving main, PR head, or a post-fix claim. Author: agent-3752. No repository edits, implementation, independent assessment, new dependencies, traffic, instrumentation or native rerun. Ordinary synthetic fruit labels; unchanged pass/log rules only.

## Method and outcomes

Reused native artifact `60cc36e2-a8df-442e-8ceb-97e8b5c2cec6` exactly. All 62 inherited regular files are byte-identical (`inherited-native-identity.txt`). This includes actual physical configs, TSV input, both native public-API sources, prior raw output, source metadata, and the original native report. Native observations are inherited, NOT newly executed. The inherited REPORT.md's statement that Rust was not run was true of that earlier measurement; this report adds initial Rust pairing.

Built a scratch git-archive of the exact base with unchanged Cargo.lock. `probe.rs` uses only public Rust Engine/Header/Request, loads each exact rule file once, reuses the ruleset, constructs fresh transactions in original order with the identical ordered name/value bytes, URI/method/protocol/addresses/ports/status, executes all five phases, records outcomes, rule messages/logdata and copied TX fields. Expanded request configs receive only request headers; response configs only response headers. Original configs receive both. No config projection, regeneration, normalization of inputs, removal of unsupported macros, or substitution was performed.

| Family | Transactions | Five-phase result equality | Complete ordered message/data equality |
|---|---:|---:|---:|
| Original request none/lowercase + response none/lowercase | 40 | 40 | 36 |
| Original minimal response | 1 | 1 | 0 |
| Expanded 14 cases × same four configs | 56 | 0 | 0 |
| Total | 97 | 41 | 36 |

Original four configs: exactly `interleaved` differs, nine other rows in each match. The two adjacent duplicate `pair`, `triple`, misses/transformed matches/retention/fresh cases are not blanket failures: see exact named rows in paired-summary.tsv. In interleaved response, native action trace is Basket / x-bASKET / Peach, retained/copied final label Peach; Rust is Basket / Peach / x-bASKET, final x-bASKET. Request analogue: native Req / x-rEQ / Peach vs Rust Req / Peach / x-rEQ. hits=3 and val=plum agree. Native and Rust rule order/IDs agree; messages 976402, 976421 and 976422 carry the differing trace/label/savedname. Original minimal reproduces the same response discrepancy at 976402. All original phases return native 1 / Rust Ok(Continue).

**Unexpected runtime discrepancies, not ordering measurements:** expanded inputs all load successfully on both implementations. 48 nonempty transactions fail Rust's first active phase with `Err(State(InvalidMacro("MATCHED_VARS_NAMES")))`. The eight empty/fresh-after rows instead fail with `Err(State(MissingVariable("MATCHED_VAR_NAME")))`. Both request and response, none and lowercase, show this. Later response/logging calls record `PreviousExecutionFailed`; request-body remains Ok(Continue) for request-side failures. Full phase sequences are retained. Native completes those exact configs, logging 7102 and 7104 for all 56 rows, plus 7101 on the 48 nonempty rows. Rust records no rule messages, with copied TX trace still START and copied name/value absent. These results do NOT show Rust expanded ordering, direct/replay/interpolation semantics, or state-retention compatibility. Do not interpret missing logs or copied TX as an ordering mismatch. No root-cause or fix claim is made.

The native longer-list non-first-seen grouping remains valid prior evidence, but cannot be paired for Rust ordering with these full macros at this base. Full configs and errors are preserved rather than weakened to make a successful comparison. Author can use original sources/fixtures now, and these same expanded files after supporting the failing paths. No independent follow-up or product implementation is performed here.

## Raw and normalized evidence

- `rust-*.raw`, `.stderr`: actual Rust public consumer results; original native `*.raw/.stderr` unchanged.
- `paired-normalized.json`: 97 paired records including each side's five phase observations, ordered rule IDs/messages/logdata, and Rust host TX reads.
- `paired-summary.tsv`: each row including complete summary/retention traces where observable; `compare.stdout` aggregate counts.
- `compare.py` parses all actual rows and asserts expected row counts. `check_observations.py` checks all 97 named outcomes and 485 phase calls per side. These validate observations, NOT engine conformance.

Normalization: native return 1 and Rust Ok(Continue) are represented as `success-continue` for these pass/log rules; API return numeric values are not assumed generally equivalent. Successful load is compared as acceptance (native directive/rule counts remain in records). Parse output quoting only; preserve ordered message strings, rule IDs and logdata without trimming, case folding or sorting. No random IDs/timestamps appear in compared logs. Native-original records contain message but no logdata, because that source prints only messages; these unchanged original configs define no logdata, and Rust logs empty data. TX raw reads are supplemental Rust observations, not compared against a nonexistent native host read. No omitted fields claimed equal. Fixture/case identity and row order preserved.

## Reproduction and separate checks

Extract this bundle to scratch, inspect sources, then `sh reproduce-rust.sh`. This uses the enclosed exact baseline git archive and locked dependencies; installed image cache is used via `--offline`. With a genuinely empty Cargo cache, provision the locked registry dependencies first, or remove only `--offline` to fetch the same locked dependencies. The binary is an external consumer example added to the scratch copy only; no committed source or dependency changes.

Build command: `RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/t1567-rust-target cargo build --offline --locked -p modsec --example t1567_probe` in scratch `source`. PASS. Initial harness closure lifetime compile error retained in build-first.stderr; fixed by a named lifetime-bearing helper, no product change. Initial operational consumer exited early on the first InvalidMacro; its partial raw/stderr retained under `rust-request-none-first-aborted.*`. The final consumer records each phase Result and continues calling later phases to observe their actual API response. Final build and all nine invocations completed exit 0; individual phase errors remain failures, never converted into successes.

Operational command: `sh run-rust.sh`, PASS process completion, **behavior differs as above**. Observation checks: `python3 compare.py` and `python3 check_observations.py`, PASS assertions with named row counts. Product unit/regression tests: NOT RUN (no product edits; this is targeted public-consumer observation, not PR acceptance). Clippy: NOT RUN. Formatting: NOT RUN. No claim these omitted steps passed. Build is a stable debug build, no optional features enabled, exact lock unchanged; versions/environment in rust-environment.txt (rustc 1.100.1, cargo 1.100.1, x86_64 Linux, PCRE2 10.46). Native v3.0.17, compiler/stdlib, component configuration and commands remain in environment.txt, native-pkgconfig.txt, native-config-summary.txt, reproduce.sh and prior REPORT.md. No special runtime environment changes; Cargo target dir and RUSTFLAGS above are the only deliberate build overrides.

Dependency metadata: `cargo metadata --offline --locked --format-version 1`, recorded cargo-metadata.json and dependency-sources-licenses.tsv (registry source, version, declared license and upstream repository). All lock registry packages use crates.io; no new/updated Rust releases, no age-admission change is asserted. Optional `cargo audit --json` on exact scratch lock completed exit 0; rust-audit.json records RustSec DB commit e6a4960f44887d97ef7978baf51dbfcb12c89ef2, 1651 advisories, 43 dependencies, no reported vulnerabilities or warnings. This is metadata checking only, not testing vulnerabilities or claiming security. cargo-deny not run/required. Native advisory/license/source checks are inherited explicitly in advisory-check.txt and prior REPORT.md, including the known published advisory; native is an isolated reference, never a product dependency. No production libmodsecurity added or used by the Rust consumer.

Limitations: participating author-side data, not independent review/assessment; fixed base only, no after-fix coverage; expanded ordering blocked by actual runtime errors. No coverage claims for keyed selections/NAMES/chains, arbitrary lists, cross-platform container order, non-ASCII, persistent state, intervention/audit output, official suites/CRS, performance, or security. No gap closure; author owns permanent regressions and bilingual gap integration.

# 初始 Rust 配对实测摘要

2026-12-16，参与设计者 agent-3737。只测试任务基线 `5500bfd96500299f674d00ca514cbc9d8c4005fe`，不是移动主线或修复后版本。未修改仓库、未实现产品、不是独立复验，未重新运行原生程序。原生包 62 个文件全部保持字节一致；相同物理规则和 TSV 输入由 Rust 公开 API 消费。每份规则只加载一次，按相同顺序创建独立事务并调用五阶段。完整源码、锁文件、基线归档、命令、环境、原始输出和规范化输出均保留。

共 97 个事务。原始四配置 40 行：全部阶段一致，36 行完整有序消息一致，四个 interleaved 行不一致；最小响应例另 1 行阶段一致、消息不一致。响应交错例官方顺序 Basket/x-bASKET/Peach，Rust 为 Basket/Peach/x-bASKET，最终名称与后续复制名称因此不同；请求 Req/x-rEQ/Peach 同理。hits=3、值 plum 一致；none/lowercase 均复现。其余原始每配置九行一致，精确行名与完整结果见 paired-summary.tsv。

扩展 56 行均加载成功，但出现额外运行时差异：48 个非空事务首个活跃阶段报 InvalidMacro("MATCHED_VARS_NAMES")，8 个 empty/fresh-after 报 MissingVariable("MATCHED_VAR_NAME")，后续阶段按真实调用记录 PreviousExecutionFailed 等结果。原生同文件全部阶段成功并有日志；Rust 无规则日志，TX.trace 为 START，复制名称和值缺失。因此这些行不能证明 Rust 的扩展排序、直接保留、回放或插值行为，不能把日志缺失误记为排序差异。没有删除宏、弱化配置或声称根因已确定。较长列表的官方观察仍有效，但该基线完整宏阻止了对应 Rust 排序观察。

规范化只统一本批 pass/log 成功阶段、解析引号及成功加载类别；保留大小写、顺序、规则 ID、消息和数据，不折叠事务或删除错误。原始程序未输出的原生 TX 读取不冒称已比较。复现运行 `sh reproduce-rust.sh`，只构建和执行 Rust，不重跑原生。稳定版调试构建、九次程序调用完成及 97 行观察断言检查成功；事务错误仍按失败记录。最初消费者闭包生命周期编译问题修复后成功，失败诊断和首次遇到运行错误而提前结束的输出保留。产品测试、Clippy、格式检查未运行，不声称通过。

版本、编译参数、环境、依赖来源和许可证声明已记录；Cargo.lock 未改，无新增升级依赖。可选 cargo audit 元数据检查成功，数据库提交和结果保留，无报告项；这不是安全性证明或漏洞测试，未运行且不要求 cargo deny。原生许可证、来源和已知 advisory 检查沿用原包。范围不含 keyed/NAMES/chain、其他平台或任意列表、非 ASCII、持久状态、干预审计、性能、安全、完整官方/CRS 测试；无差异关闭结论。作者负责永久回归与双语 Gap 集成。
