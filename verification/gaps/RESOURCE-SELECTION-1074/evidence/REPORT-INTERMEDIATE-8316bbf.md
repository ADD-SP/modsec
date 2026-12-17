# T-2274: measured author-side BEFORE / AFTER

Measured by participating Designer agent-5379. **Not independent evidence.**
Product checkout untouched; all work in disposable scratch. This report supersedes
only the pending-AFTER status in REPORT-BEFORE.md, not its observations/provenance.

## Fixed endpoints and inputs

- BEFORE: actual task workspace.base `3d5f6235fc27a3581554381b17b7be4092e966eb`.
- AFTER: concrete requested production checkpoint `8316bbf358f7220499a1b647c811e8cc9354ef98`.
- AFTER job: `job-0000000000004283`, exit 0. Clean detached disposable source clone;
  endpoint-after.txt and raw/source-after.out record the exact checked endpoint.
- Same 17 preserved configurations and inputs.tsv, no regeneration. 14 configurations
  accepted, 3 rejected by both; 97 fresh transactions per engine within reused rulesets.
- BEFORE measured BOTH newly compiled source clients against the same physical files.
  AFTER compiled the Rust client against the exact production checkpoint and compared
  its actual execution with preserved original native-before.tsv. The native client was
  compiled again but NOT executed again in AFTER; native comparison data are BEFORE.
- Native: installed unmodified v3.0.17 public C++ interface, pkg-config modsecurity,
  processURI(uri,method,"1.1"), tx.m_rulesMessages. Rust: public tx.messages().
- Restored inputs are byte-identical per inputs.sha256. Scratch disappeared between
  resumed workspaces, so BEFORE-to-AFTER inode continuity was LOST and was disclosed.
  physical-restored-before-after.txt and physical-restored-after-after.txt prove hash,
  device/inode and length stability within the AFTER job only. No claim of uninterrupted
  historical physical files. The two engines used shared physical inputs for BEFORE;
  AFTER used the byte-identical restoration. Historical public-comment inodes unknown.

## Actual behavior, separate from assertions

| Metric | Native original | Rust BEFORE | Rust AFTER |
| --- | ---: | ---: | ---: |
| Successful connection/phase returns | 582 | 532 | 582 |
| MissingVariable errors | 0 | 10 | 0 |
| PreviousExecutionFailed errors | 0 | 40 | 0 |
| Native-derived assertion contract | 27/27 | 13/27 | 15/27 |
| Full ordered configuration agreement with native | reference | 8/17 | 8/17 |

Counts include cumulative message snapshots, not independent cases. URI-only native
returns are retained raw, excluded from normalized comparison. Three load rejections
count among the eight agreeing configurations; agreement is NOT all-execution success.
Error wording is not compared. Native assertions and compatibility are distinct tests.

AFTER fixed missing-TX completion errors. It did **not** close the measured visibility
differences. Every computed/header/missing selected tx1 still reads empty/count-zero
on Rust while native reads fig/count-one, with direct fig and later-phase witnesses.
Exact ordinary example: cases/computed-before.conf plus its inputs.tsv rows gives:

- tx0 POST without route: writes RESOURCE.seed=fig unbound; both read fig.
- tx1 GET, X-Route:go: TX.bucket expands from absent, then selects that computed key.
  Native rule984004 msg `read=fig`, logdata `fig`, rule984005 count-one and984007 fig.
  Rust rule984004 msg `read=`, empty logdata, rule984006 count-zero, no fig witness.
  Native984012 later-fig fires phase2; Rust does not. Both complete AFTER.
- tx2 final unselected GET in the original reconstructed trio: both read fig.
- Additional control tx3 selected PUT writes lemon; tx4 selected GET reads lemon on
  both; tx5 unselected GET native reads lemon, Rust reads fig for selection-before.

`missing-before` now has the same empty-read/count-zero difference instead of errors;
`header-before` present-empty X-Label has the same difference. Selection AFTER write
(`computed-after`, `missing-after`, `header-after`) now agrees on unselected tx5 lemon,
but still differs on selected tx1. Selected-first writers (`computed-empty-first`,
`header-empty-first`) still differ: subsequent unselected tx1 native fig/Rust empty.
Altered member/fruit/IDs (`altered-computed`, pulp/plum/mango/quince,985xxx) still differs
on selected tx1, so the observation is not confined to the original example labels.

Unchanged agreements: exact public-item1 fence, literal named and dynamic named key
controls both before/after selection, and three load rejections. Named nonempty keys
remain isolated: selected lemon does not replace unbound fig. Named negative/header
alternate and absent-member/negative predicates, retained message/logdata and later
phase observations remain included in full ordered comparison. Selected->selected
empty-key write/read remains successful. There is no inferred native internal identity
claim. `setvar:TX.bucket=` is rejected by BOTH in the three explicit-empty-* files;
these are rejection controls, not successful explicit-empty-key execution evidence.

## Public provenance and reproduction

REPORT-BEFORE.md details complete paged public-discussion retrieval and unspecified
historical bytes. Exact495-byte public fence: cases/public-item1.conf SHA256
`51ceaf1e05ffb70444d76e8e5723b315fc7ec41904cf122d338f3153f6c8b1cb`.
Items2/3 were prose; these synthetic configurations reconstruct disclosed behavior,
not unknown historical bytes. No source instrumentation or private archived tools.

Sources: native.cpp, client/src/main.rs, client/Cargo.toml and Cargo.lock;
all input bytes: cases/*.conf and inputs.tsv. Commands: REPRODUCE.md/run.sh.
Raw ordered observations: raw/native-before.tsv, raw/rust-before.tsv,
raw/rust-after-8316bbf358f7220499a1b647c811e8cc9354ef98.tsv, and corresponding stderr.
Normalized, comparison and assertion JSONs explicitly label before/after endpoints.
Normalization preserves row order, case/transaction/phase/rule, message and logdata.
Version/build configuration allowlist: versions-before.txt, source/build logs.
No full environment, cache/credentials configuration, binaries or target artifacts.
AFTER job did not separately recapture compiler/runtime versions: versions-before.txt
is scoped to BEFORE, not proof of every AFTER environment property. AFTER has exact
source endpoint, locked client build command and build logs. Default caches, not an
uncached-build claim. Both runs use ordinary local finite fruit pass/log only.

## Separately tracked checks

- BEFORE: C++17 source build passed; locked Rust client/affected dependency build passed;
  separate `RUSTFLAGS='-D warnings' cargo build --locked --manifest-path .../client/Cargo.toml`
  passed (logs retained). Initial mismatched copied lock root package name was corrected
  before successful measurements, no dependency version/product edits.
- AFTER exact8316bbf: C++17 source build passed (not reexecuted); default-debug locked
  Rust client build passed and measured execution completed. Separate same locked build
  with RUSTFLAGS=-D warnings passed, raw/rust-build-warnings-after.out.
- Behavioral comparison FAILS as above. Job exit0 only means measurement completed,
  not that compatibility assertions passed. Do not use exit0 as closure evidence.
- No Designer product regression tests, workspace tests, Clippy, fmt, coverage or Safety
  verification. Those remain author/reviewer responsibilities. No implementation commits.

Limitations: public rule-message and phase-return comparison only; no full audit/error
log equivalence, expiry/deletion/restart, other namespaces, broad macro semantics,
setrsc/empty-operand changes, official/CRS/random tests or universal compatibility claim.
No network traffic, intervention calls, actual policies, credentials, instrumentation
or security research. Further AFTER measurement requires a concrete exact-checkpoint request.

## 中文摘要

本报告为参与设计者的作者侧实测，不是独立验证。基线为3d5f6235，修复端点为8316bbf3；
共享输入恢复后字节校验一致，但跨工作区物理文件连续性已丢失并披露。原版观测复用BEFORE数据。
AFTER缺失TX的执行错误已消失，但选中空键时可观察读值差异仍在：原版fig，Rust空值；
17个配置仅8个完整顺序记录一致，原版断言27/27，Rust从13/27变为15/27，不能宣称差异关闭。
