# T-2274: measured author-side BEFORE / final AFTER

Participating Designer agent-5379 measured these results. **Author evidence, not independent verification.** Product untouched; clients compiled from retained source in disposable checkouts.

## Endpoints and provenance

- BEFORE actual task workspace.base: `3d5f6235fc27a3581554381b17b7be4092e966eb`.
- Final AFTER requested production checkpoint: `0686cdfd9f64a177818408142600e461aa019d22`.
- Final AFTER job `job-0000000000004301`, exit 0; verified clean detached source endpoint in endpoint-0686cdfd9f64a177818408142600e461aa019d22.txt.
- Original BEFORE evidence and public-comment provenance remain in REPORT-BEFORE.md. The superseded intermediate8316bbf measurement is preserved in REPORT-INTERMEDIATE-8316bbf.md; its remaining differences do NOT describe final AFTER.
- Seventeen preserved configurations, 14 accepted and 3 rejected by both; 97 fresh transactions per engine, rulesets reused within each configuration. No input regeneration.
- BEFORE ran both compiled clients against identical shared physical rule/input files. Final AFTER rebuilt Rust against the requested checkpoint and reused original unmodified installed v3.0.17 native BEFORE observations. Native client was compiled again, NOT executed again. No claim of a newly measured native AFTER.
- Scratch resets lost cross-turn physical inode continuity. Byte-identical restored inputs checked against inputs.sha256; physical-pre/post-0686cdf*.txt prove identical hash/device/inode/size within final AFTER job. Historical public-comment inodes unknown.

## Actual observations, distinct from assertions

| Metric | Native original | Rust BEFORE | Rust final AFTER |
| --- | ---: | ---: | ---: |
| Successful connection/phase returns | 582 | 532 | 582 |
| MissingVariable errors | 0 | 10 | 0 |
| PreviousExecutionFailed errors | 0 | 40 | 0 |
| Native-derived explicit assertions | 27/27 | 13/27 | 27/27 |
| Full ordered configuration agreement | reference | 8/17 | 17/17 |

Final AFTER matches every normalized ordered row in the measured configurations, including retained messages/logdata, counts, direct positive/negative predicates, absent-member controls, later phase witnesses and completion returns. Three rejection-only configurations count among17; agreement does not imply successful execution of those files. Rejection reason wording remains raw, not compared literally. Message snapshots are cumulative, not independent cases.

Concrete computed-before trio: unbound POST writes fig; routed GET selects computed-empty TX.bucket and now reads fig with count-one/direct-fig/later-phase witnesses, matching native; final unselected GET reads fig. Genuinely absent TX.missing selection and present-empty X-Label selection now also match. Selected PUT lemon persists into subsequent selected and unselected reads. Selection after writes and selected-first writers match. Named nonempty literal/dynamic keys remain isolated from unbound fig, with named/header alternate and absent/negative controls included. Altered member pulp/fruits plum,mango,quince and985xxx IDs also match. This is observable behavior evidence, not a claim about internal collection identity.

Important boundary: three explicit-empty-* files contain `setvar:TX.bucket=` and are rejected by BOTH. They are load-rejection controls, NOT successful explicit-empty-key execution evidence. Exact public-item1 fence is tested separately. Public items2/3 supplied prose, not historical rule/input bytes: retained reconstructed synthetic inputs are not falsely represented as those unknown bytes. See REPORT-BEFORE.md for exact public fence hash and disclosure.

## Sources, raw records and reproduction

Sources: native.cpp, client/src/main.rs, client/Cargo.toml/Cargo.lock. Shared input bytes: cases/*.conf and inputs.tsv, inputs.sha256. Original public source excerpts retained. Public interfaces: C++ pkg-config modsecurity, processURI(uri,method,"1.1"), tx.m_rulesMessages; Rust tx.messages(). No instrumentation or intervention API.

Raw data: raw/native-before.tsv, raw/rust-before.tsv, raw/rust-after-0686cdfd9f64a177818408142600e461aa019d22.tsv and stderr/build logs. Corresponding normalized/comparison/assertion JSONs preserve case/transaction/phase/rule/message/logdata and row order. Native numeric success and Rust Continue normalize to COMPLETE; native-only URI return retained raw but excluded from common comparison. Load rejection wording omitted only from normalized equality. No timestamp/random-ID normalization needed in retained message fields.

REPRODUCE.md and run.sh provide commands. Final reproduction uses a fresh disposable source checkout at exact0686cdf, the preserved files and `bash "$ROOT/run.sh" after-0686cdfd9f64a177818408142600e461aa019d22`; no regeneration. Inspect JSON outcomes, not just script exit status.

## Checks tracked separately

- BEFORE source C++17 build, locked Rust client build, and separate RUSTFLAGS=-D warnings locked build passed (retained logs).
- Final AFTER C++17 source compile passed, not native reexecution. Locked default-debug Rust client/dependency build passed; separate RUSTFLAGS=-D warnings build passed, raw/warnings-0686cdf*.out.
- Behavioral run and comparison passed within above scope, 17/17 ordered configurations and27/27 Rust assertions.
- Allowlisted final versions: rustc1.100.1 (20ddd0171 2026-11-25), cargo1.100.1, Debian c++14.2.0-19, pkg-config modsecurity3.0.17, flags `-I/usr/local/include -lmodsecurity`; versions-0686cdf*.txt. Native observations' original environment remains scoped to versions-before.txt. No full environment/cache/credential capture. Default caches: not an uncached-build claim.
- No Designer product edits/commits, regression suite, workspace tests, Clippy, fmt, coverage or Safety verification. Author/review responsibilities remain separate.

Limitations: finite benign synthetic ordinary fruit pass/log only. Rule-message/common phase-return observations, not full audit/error-log equivalence. No expiry/deletion/restart, other namespaces, broad macro semantics, setrsc/empty-operand changes, official/CRS/random tests, traffic, real policies, credentials, vulnerability/security research or universal compatibility claim. Source-only archive excludes executable/target/product checkout. Further measurement requires a concrete exact-checkpoint request; no polling.

## 中文摘要

参与设计者作者侧实测，非独立验证。基线3d5f6235；最终修复端点0686cdfd；原版结果复用BEFORE实测。最终17/17配置完整顺序观测一致，Rust断言27/27，582次阶段/连接返回成功，无缺失TX执行错误。计算为空、真正缺失、空请求头选择、命名键隔离、先后写入和后续阶段、变更标签均在所测范围一致。三个显式空赋值配置为双方拒绝加载的对照，不是成功执行证据。跨轮物理文件连续性丢失已披露，字节恢复校验一致，同一AFTER工作内物理文件稳定。不能据此宣称全面兼容或独立验收通过。
