# T-2079 paired BEFORE / current published-head AFTER

Participating-design measurement, NOT independent verification or review.
Measured AFTER 2026-12-17 at exact published #1023 head
`f3167537aba2a7fc9caed3f4aa7bb59bb730467d`, verified against primary git HEAD,
get_task.sha and read_pr.head. BEFORE was actual task workspace.base
`751899b14aaaaf97ecc4ef466eca9664d0a6e392` (original REPORT.md preserved).
No primary/product changes. The temporary example is identical rust.rs from BEFORE.

## Reproduction and input identity

Original scratch files did not survive task reactivation. The original source/input/raw
archive abe7a176-0383-4551-ab3f-023dbdbfe62a was restored at its original canonical
path `/tmp/t2079-before`. Byte identity of all six config files and both ordered input
files was verified using original fixture-sha256.txt (after-input-check.txt, all OK).
No fixtures were regenerated or edited. Inode identity across turn reset cannot be
claimed. Both client programs address these same physical config/input paths; native
observations from their original actual execution are reused unchanged, not simulated
or rerun. This is the explicit requested native-result reuse, not a new native build.
Native public C++ client source and original successful build log/commands, runtime
version/components and native source-release check are preserved. Native library was
the supplied unchanged local v3.0.17, not rebuilt from scratch (original limitation).

Extract this archive into /tmp to restore `/tmp/t2079-before`. Run:

    bash /tmp/t2079-before/reproduce-after.sh /workspace /tmp/t2079-before

The script archives the exact head, adds the unchanged public Rust client only in
scratch, builds locked dependencies with `RUSTFLAGS='-D warnings'` and a clean target,
then runs the same ordered 30 transactions for each body-access configuration.
It includes optional commands to rebuild the executable C++ client and reproduce native
results on the identical physical paths, using public unchanged local v3.0.17 API.
Do not call generate.py: exact fixtures are already present. Original reproduce.sh
recreates BEFORE (and overwrites BEFORE raw files, so use a separate extraction).

## Actual current-head findings

All six complete rule configurations load successfully. Both sides complete 60/60
transactions; native public stage returns 1, Rust exposed stage returns Continue.
Native URI stage has no separately returned counterpart in the Rust client.

`after-comparison.txt` records exact ordered header and retained message comparison
by config, transaction index and URI: **0/60 differing transactions AFTER** versus
**36/60 BEFORE**. No wording normalization was needed. Every compared message includes
rule ID, message label, and expanded logdata. Rust TXGET values are preserved directly;
native collection observations are through independent downstream logdata, not a native
collection getter. The child and after labels expose TX assignments and final capture.

Distinct pears/plums: hits=2, children=1, labels=seed-plums-pears, childlabel=pears,
capture=pears on both; reversed URI gives seed-pears-plums. Repeated-equality controls
remain distinct from single successes. Two-success mixed controls retain both effects;
one-success, no-success and absent inputs agree. Later gate miss keeps query and
hits-child effects but emits no chain message; gate success emits one chain message.
Fresh absent transactions after successful ones show no carryover.

Each body-access configuration retains 13 chain messages and 30 downstream after
messages at headers, unchanged after body. BodyAccess On additionally retains exactly
30 phase2 messages; Off none. All message order, IDs and labels agree, including later
miss controls. Raw files preserve every observation, not just aggregate counts.

## Separately tracked checks / limits

- Build: exact head, locked, dev configuration, clean /tmp/t2079-after-target,
  -D warnings; passed (18.74 seconds), after-build.log.
- Measurement execution: both 30-case configs passed (client exit 0); original
  native measurements validly reused, AFTER Rust actual source build executed.
- Comparison: compare-after.py passed; after-comparison.txt.
- Repository tests, Clippy, formatting: NOT run by this measurement assignment.
- No production edits, native instrumentation, new dependencies, intervention calls,
  real policies/corpus, offensive/security testing or network traffic. No binaries
  included. No merged-head measurement; no claim beyond these finite benign cases.
- See original REPORT.md for additional omitted phases and APIs.

## 中文范围说明

这是参与设计者的实测资料，不是独立复验或审查。当前发布提交与原始基线均明确绑定。
原始临时目录在重新激活后不存在，因此从原始存档恢复同一路径，并逐项核对规则与
事务输入的字节散列；不能声称跨轮次保持同一 inode。未改动输入，复用原生 v3.0.17
此前实际结果，以全新目标目录源码构建并执行当前 Rust。60 个普通水果标签事务的
有序规则消息、下游 TX 标签、捕获、后续失败和阶段保留结果均一致；原基线有 36 个
事务不同。不涵盖合并后版本、完整兼容性或独立验证。未修改产品代码，未进行安全
测试、干预、插桩、外部流量或真实策略测试。
