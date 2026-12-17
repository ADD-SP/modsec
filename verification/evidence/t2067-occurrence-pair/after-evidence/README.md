# T2067 paired before/after evidence / 修复前后对照证据

Participating author-side evidence only: NOT independent review or acceptance.
Before: a03736baf8572108138f6b3c9c77edfce0a4b2e5.
After: 92d34511dd99e8f954d5e0aa4963cb35e08bd09f.
Original public source: PR #1005 comment 7791238434; complete previously read
public body and exact fixture bytes retained in occurrence-before/public-comment.txt.
Historical prototype evidence is deliberately NOT used as production-head evidence.

## Results
Both endpoints: exactly 32 transactions and 92 retained messages per engine.
After rerun rebuilt both public API clients from the previously inspected source.
Both consume identical shared physical files within each paired run. Fixtures,
client source, configuration order, inputs and lifetime generations are unchanged.
Both generations are constructed before any transaction runs.
Native is installed unmodified ModSecurity 3.0.17; source tar hash and allowlisted
versions are recorded. No production library source edits, instrumentation,
intervention queries, traffic, real policies, unsafe testing or real logs.
Raw outputs contain only synthetic fruit transactions and their generated logs.

Before: 20 known origin mismatches (grapefruit 8, persimmon 4, gooseberry 8).
After: 0 origin mismatches; all 20 original instances now agree.
- grapefruit: own actions-a.conf:4, not same-ID actions-b.conf:3.
- positive persimmon chain: starter chain-a.conf:4, not standalone chain-b.conf:2.
- anonymous actual ID 0 gooseberry: anonymous.conf:4, not absent origin.
Native origin is retained RuleMessage.m_rule.getFileName/getLineNumber, never
inferred from ID, labels or zipped declaration positions.
No new anomaly observed in this finite scope. Original b6fd5e/3d52f3 public
observations remain historically separate; those endpoints were not rerun here.

Ordered IDs, messages, data, phases and ordered tags agree. All 160 phase calls
per side complete (native 1, Rust Ok(Continue)); these values are retained
separately, not asserted equal as integers. Static association of all 16 top-level
declarations agrees with expected files/lines, labels and chain sizes in both
generations. No-message declarations, conditional skips, negative chains,
originless static load, legacy ID projections and snapshot stability remain checked.
Legacy ID APIs are not treated as runtime occurrence identity.

compare-endpoints.py independently compares deterministic raw before/after
records after replacing only their two recorded fixture-root prefixes. Native:
zero changed selected records. Rust: exactly 20 MSG origin fields changed,
no other selected input/message/tag/phase/declaration/legacy/state records changed.
Nondeterministic native RAWLOG IDs and Rust transaction IDs are retained raw,
not collapsed or claimed equal across engines. See before-after-record-changes.json.

## Reproduction
Use the supplied kon-modsec image and disposable product clones at each SHA.
No binaries or build products are in this archive. Both clients compile from source.

    PRODUCT=/path/to/before-clone bash occurrence-before/rerun.sh
    PRODUCT=/path/to/after-clone bash occurrence-after/rerun.sh

Scripts check exact HEAD and add only an example in each disposable clone.
They build a native executable under /tmp, not the archive. Paths recorded in raw
observations reflect the original execution directories. compare.py uses current
physical paths on rerun. Endpoint comparison script describes original raw records;
update its two root literals if comparing newly rerun observations at other paths.

## Separate check ledger (after SHA above)
- Native build: c++ -std=c++17 -Wall -Wextra client.cpp plus pkg-config flags:
  PASS, occurrence-after/out/native-build.log.
- Rust build: cargo build --locked -p modsec --example occurrence_pair:
  PASS, occurrence-after/out/rust-build.log.
- Paired execution: rerun.sh and compare.py: PASS; 32 transactions, 92 messages,
  zero origin differences. occurrence-after/run.log and out/*.tsv/json.
- Targeted existing regression: cargo test --locked -p modsec --test rule_origin:
  PASS, 17 passed, zero ignored/filtered. out/test-rule-origin.log.
- Formatting, Clippy, broad workspace tests: NOT RUN for this evidence-only task.
  No product changes or project-authored unsafe objects affected. No coverage claim.
Build artifacts may be reused; not a cold-cache or independent container claim.
Baseline ledger remains in occurrence-before/README.md.

Recommended checked-in format: extract this source-only bundle beneath
verification/evidence/t2067-occurrence-pair/ (rather than commit compiled tools),
retain README, source clients, fixture files, full public body, raw synthetic
observations, summaries and manifest. No private environment or cache contents.
Do not replace permanent typed regressions with these observations.

## 中文摘要
本报告属于参与设计者的作者侧证据，不是独立审查或验收。修复前固定版本
为 a03736ba，修复后为 92d34511。使用同一客户端源码、同一物理夹具文件
（每次双方共享）、相同调用顺序和两代规则集，双方各执行 32 个事务并保留
92 条消息。原有 20 个来源关联差异全部消失，本范围没有新增异常；具体为
8 条 grapefruit、4 条成功链 persimmon、8 条实际 ID 0 的 gooseberry。
原生结果与之前相比未变，Rust 选定记录仅有这 20 个来源字段变化。
修复后定向回归 17 项通过；格式、Clippy 和全工作区测试未在本证据任务运行。
未调用干预接口、未插桩、未进行安全测试、未发送流量、未修改产品源码。
完整源码、输入、原始合成观测、版本及复现命令均保留，不含二进制。
