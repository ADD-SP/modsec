# Composed source defaults for later phases

- **ID/category/status:** COMPOSED-DEFAULT-PHASE-001 / compatibility difference / fixed in PR #989; awaiting independent review and merge.
- **Scope:** `Engine::load_sources_composed`, supported pass/log default-action transformations indexed by phases 1–5. Does not claim support for additional action or transformation kinds.
- **Observed at:** base `3ef2a0e814bbc7619d233ab61e79304bdee655d3`; implementation under measurement `30d63fa2eccfb95a8e576fe80efe22a5e3b7c84d` (PR head additionally includes phase-isolation test at `8552c1e1c86917da2057ae620c8a5594e7859a7b`).
- **Reference:** installed unmodified public ModSecurity v3.0.17, runtime `whoAmI` and `pkg-config` verified; source-built Rust clients compiled from the exact before/after checkouts.
- **Reproducer/evidence:** [`paired-before-after-source-only.tar.gz`](paired-before-after-source-only.tar.gz), SHA-256 `b29929b10c18707ef35f150f5d24d217f350427bae5ad9f94ad620a68399f989`. Its `REPORT.md` gives commands, versions/provenance, constraints and limitations. It retains exact physical fixtures and byte-joined controls, Rust/native client source, per-invocation raw ordered stdout/stderr/exit status, build logs, normalizer and reproduction scripts. Archive is source/text only (no binaries or cache).

## Reproduction and observations

In the prescribed `kon-modsec:swarm-v2` environment, restore the archive as `D`, provide clean repository checkouts at the two recorded SHAs and run:

```sh
bash "$D/reproduce.sh" >"$D/run.out" 2>"$D/run.err"
```

This source-builds the clients, reads the same physical files for repeated public loads and for the literal-byte-concatenated joined control, and checks retained ordered `(id,msg,logdata,tags)` observations at each phase. It captures 54 final invocations (18 configurations × native/before/after): all succeeded. At base, 8/18 configurations differed: the composed phase-2+ cases were rejected; native accepted them. After the change, acceptance and ordered retained observations matched in 18/18. Joined controls with duplicate same-phase defaults were rejected by native and both Rust versions. The matrix covers phase 2–5, phase separation, transforms on either side of a physical-unit boundary, noncommuting declaration order, local per-rule `t:none`, continued declarations, and positive/negative fruit-label controls.

This is finite synthetic offline evidence, not an independent review or proof of full compatibility. See archived report for exact per-case observations and boundaries. No intervention behavior, body/response variable behavior, audit delivery, or unsupported action kinds are claimed. `SecDefaultAction` containing `t:none` remains rejected; it is not treated as a supported reset.

## Cause and repair

Previously, composed loading accumulated supported transformations only as the phase-1 default. v3.0.17 applies each phase's applicable defaults across the loaded rules, including declarations later in the composed source sequence. The implementation now accumulates those existing supported declarations by phase and emits phase-specific defaults in source/declaration order; the existing allowlist and validation remain in force. Permanent typed regression: `cargo test -p modsec --test composed_sources --locked` (including phase isolation, ordering and reset coverage).

## Safety scope

No project-authored `unsafe` code or FFI was added or modified by this change; §6.4 object evidence is not applicable.

## T-2028 follow-up measurement (PR #1000)

This separate paired measurement must not be confused with the historical #989 measurement above. The historical evidence used `3ef2a0e814bbc7619d233ab61e79304bdee655d3` / `30d63fa2eccfb95a8e576fe80efe22a5e3b7c84d`, and found 8/18 discrepancies before and 18/18 matches after. T-2028 measured its own task base `401a399a6069bf2bb5ab6fd2c2c13371e1845f3c` against the first #1000 implementation `46364a2ff1deec27a8ad97b3de9facaec89c0e73` (not the later integrated `f5f5d5c95486e94f5cf01b630a28adda5ee3c1a1`). The new paired fixtures use PaPaYa/GuAvA and new identifiers, independently of the historical record.

The public #989 discussion was read through `next_offset=null`; the full item body for comment 7790278362 was used as source evidence and is retained in `T2028-paired-public-client-evidence.tar.gz`. Both source-built consumers are derived from its public client examples. They load the same physical files and identical inputs against the unmodified installed public v3.0.17, before and after. The archive records versions, exact commands, source and fixture hashes, raw ordered output/error, normalizations and limitations. It reports 5/14 configurations matching before and 14/14 after; nine before mismatches are distinct-phase defaults in one unit. Same-phase duplicate controls continue to reject. The comparison includes ordered transaction/phase observations, reversed/interleaved/five-phase defaults, isolation, local resets, fresh transactions and repeated loads. These are finite fruit-label pass/log examples only, not random or suite results.

Reproduction materials and all raw results: [`T2028-paired-public-client-evidence.tar.gz`](T2028-paired-public-client-evidence.tar.gz), SHA-256 `a4fb04dfb787605698d9cfa3d5e832d24494f0a25652b9d97127dfee1414dad7`. Its report distinguishes the checked-out `46364a2f` after measurement from integrated `f5f5d5c9`; the latter was not measured by this paired run. This evidence is participating author-support measurement, not independent review or acceptance.

### 中文：T-2028 后续测量（PR #1000）

此配对测量与上方历史 #989 测量相互独立，不应混为一谈。历史数据使用 `3ef2a0e814bbc7619d233ab61e79304bdee655d3` / `30d63fa2eccfb95a8e576fe80efe22a5e3b7c84d`，修复前 18 项中 8 项不一致，修复后 18 项匹配。T-2028 单独测量任务基线 `401a399a6069bf2bb5ab6fd2c2c13371e1845f3c` 与 #1000 首个实现 `46364a2ff1deec27a8ad97b3de9facaec89c0e73`；并未测量后续集成版本 `f5f5d5c95486e94f5cf01b630a28adda5ee3c1a1`。本次使用 PaPaYa/GuAvA 和新规则编号，与历史夹具独立。

已读取 #989 公开讨论至 `next_offset=null`，并以评论 7790278362 的完整正文作为来源证据，保存在 `T2028-paired-public-client-evidence.tar.gz`。两端客户端均从公开示例源码编译；使用完全相同的物理规则文件和输入，对照未经修改的已安装 v3.0.17。归档包含版本、命令、源码/夹具哈希、原始有序输出与错误、规范化规则及局限。结果为修复前 14 项中 5 项匹配、修复后 14 项匹配；修复前九项差异均为一个单元内不同阶段默认动作。相同阶段重复声明仍拒绝。覆盖顺序观测、逆序/交错/五阶段、隔离、局部重置、新事务及重复加载。仅为有限合成水果标签 pass/log 示例，不代表随机验证或测试套件结果。

完整复现材料与原始结果见 [`T2028-paired-public-client-evidence.tar.gz`](T2028-paired-public-client-evidence.tar.gz)，SHA-256 `a4fb04dfb787605698d9cfa3d5e832d24494f0a25652b9d97127dfee1414dad7`。报告明确区分测量时检出 `46364a2f` 与集成版本 `f5f5d5c9`；本次未测量后者。此为实现团队支持测量，非独立审查或验收。
