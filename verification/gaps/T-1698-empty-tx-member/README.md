# T-1698 paired author-side and native participating-design measurements

## Scope and reproduction

Unchanged local public ModSecurity 3.0.17, ordinary offline synthetic pass/log only.
The native and Rust measurements are author/participating-designer evidence, not
independent verification or an engine-wide compatibility claim. No instrumentation,
extensions, private helpers, interventions, traffic, or security testing.

From this directory execute:

```sh
./run.sh
python3 check_observations.py
```

The executable is rebuilt from `native.cpp` by the exact command in `run.sh`:
`c++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o native`.

For each `fixtures/*.conf`, `./native fixtures/NAME.conf fixtures/transactions.txt`
loads that physical file once, then creates three fresh transactions in input order
GET, POST, GET, URI `/fruit`, version `1.1`. Config is entirely in each rule file:
`SecRuleEngine On`, phase 1 pass/log, no includes/default rules/other setup.
`processURI(uri, method, version)` precedes `processRequestHeaders()`.
The client reports actual public retained `m_rulesMessages` in list order, including
rule ID, message and data. It queries the public TX collection's `resolveFirst`
and `resolveSingleMatch` before processing and after request headers, never writes
host state, and deletes the returned caller-owned VariableValue copies.
No processConnection, bodies, response stages or logging phase are exercised.

Native observations are in `raw/`; the first Rust prior/corrected pairing against
these exact seven files is retained in `paired-bare-tx/`. It shows six files with
unsupported bare `&TX` count targets rejected at load on both Rust revisions, so
those six do not provide Rust runtime observations. The public-comment minimal file
loads on both and demonstrates the corrected ordered continuation. To satisfy the
both-load condition for conditional/count/nonempty controls, the designer is
preparing a second shared-file set using supported named `&TX:<key>` counts; its
native and Rust outcomes will be appended rather than replacing these original
observations. These reports must not be described as independent verification.

## Measured results

All seven configurations load successfully; all 21 transactions return 1 from
both processURI and processRequestHeaders. Fresh host TX empty/fruit/seed keys
are absent before each transaction, including the final GET after POST.

| File | Loaded rules | GET / POST / GET observations |
|---|---:|---|
| action-empty | 9 | before, assignment, after, count-one messages each; seed=pear; empty key absent; apple not visible |
| action-named | 9 | before, assignment, after, count-two, apple-all-TX, apple-named messages each; fruit=apple and seed=pear |
| conditional-empty | 9 | GET miss: before/after/count-one; POST hit: before/assignment/after/count-one; final GET same as first |
| conditional-named | 9 | GET miss: before/after/count-one, fruit absent; POST hit: before/assignment/after/count-two/apple-all-TX/apple-named and fruit=apple; final GET fresh |
| action-no-assignment | 9 | before/control/after/count-one; seed=pear, apple absent |
| minimal-empty | 8 | before/assignment/after/count-zero; no seed, no empty-key value, no apple TX value |
| public-7764104556-empty | 2 | IDs 916980 then 916981, msg candidate then continued, empty data; no empty-key value |

The actual IDs and complete data are in raw/*.stdout. All stderr from final
fixture runs is empty. The observational check script checks each transaction,
counts, expected messages and host readbacks. It is not a Rust comparison.

**Storage is observably distinguishable here:** the empty literal member does
not add an item counted by `&TX`, does not make apple visible through `SecRule TX`,
and is absent through exact public empty-key lookups. A nonempty member does add
an item and makes the value visible through both unkeyed TX and named TX:fruit.
With no seeded entry the count is zero. This is stronger than inferring storage
from a successful return, and does not equate unrelated literal/dynamic forms.

The public-comment minimal config is transcribed from #858 comment 7764104556
verbatim as displayed (including IDs, RHS and messages). Downloading its original
artifact 2fb9f2a5-c924-4bda-8a20-5b90cd0ca0ea returned `artifact unavailable`.
Thus it is a public-text reproduction, not claimed byte-identical to an original
archived file or original full transaction sequence. Our input path/sequence is
explicit above. Prior and corrected Rust observations remain the author's work.

## Source-grounded interpretation, not blanket error suppression

Retained unchanged source is under source/; release-source-comparison.json checks
all nine retained source/license/metadata files against Appendix A's official tar
and records SHA-256. All match. Tar digest matches Appendix A. Installed runtime
and pkg-config both identify 3.0.17; installed library digest/linkage retained.

- seclang-scanner.ll recognizes `TX` and `TX.` as VARIABLE_TX; the latter enters
  the following lexical state. With the literal empty member, the grammar's
  VARIABLE_TX-alone production constructs Tx_NoDictElement.
- seclang-parser.yy has separate VARIABLE_TX run_time_string -> Tx_DynamicElement
  and VARIABLE_TX-alone -> Tx_NoDictElement productions.
- actions/set_var.cc computes targetValue but only the Tx_DynamicElement cast
  takes the TX storeOrUpdateFirst branch. The unmatched case has the original
  `// ?` no-op branch and returns true. Thus assignment action evaluation and
  later log/rule continuation are not aborted in this ordinary literal case.
- variables/tx.h and collection/backend/in_memory-per_process.cc distinguish
  full-TX enumeration, exact empty-key resolve, and storage. There is no general
  storage-layer rejection of empty string keys in that implementation.

Therefore these results support aligning this literal rule behavior, NOT arbitrary
InvalidName suppression, blanket empty-name acceptance, nor changing the Rust host
name-validation API. Dynamically expanded empty names, unset/arithmetic assignments,
other collections and MATCHED_VAR_NAME were not measured. Do not infer their
behavior from these files. Author must retain typed genuine host invalid-name
errors and decide the narrowly source-grounded rule representation/path.

No product unsafe or FFI was edited. Native research client is not a production
native dependency; no direct §6.4 product impact from this artifact. Author/Driver
must assess any indirect affected project-authored objects in the actual Rust diff.

## Environment, provenance, advisories and limits

raw/environment-allowlist.txt contains only UTC date, architecture/compiler,
pkg-config flags/version, LANG/LC_ALL/TZ, official tar and installed-library
hashes and executable linkage. raw/reference-feature-summary.txt selects only
reference Makefile build/optional-library settings, never a full environment.
No dependency additions or Rust release/version/lockfile changes are involved.

License/source inspection: retained Apache-2.0 LICENSE and release tar comparison.
Offline published advisory metadata checked in the official release CHANGES and
SECURITY.md; CHANGES v3.0.17 lists fixed GHSA identifiers. This is bounded local
metadata inspection, not an exhaustive current advisory audit; no advisory behavior
or security input was investigated. No network was used. Optional cargo audit and
cargo deny were not run or treated as gates.

Build ledger: initial C++ -Werror build rejected a copied range-loop variable;
changed to const reference and rebuilt successfully. Initial proposed `%{&TX}`
macro is rejected at load by the public reference; its failed config/output are
retained as raw/initial-invalid-count-macro.*. Final cases instead measure count
through normal SecRule &TX predicates (zero/one/two), not an unsupported count macro.
No failed observation is called a pass or silently skipped. Final build and all
seven executable runs succeeded; observational checks succeeded. No Rust tests,
Clippy, formatting, coverage, official/CRS suites or exhaustive grammar claim.
No audit-file fidelity, response/body semantics, persistence, concurrency or hidden
internal-state proof. Exact public readbacks and rule continuation only.

## 中文摘要（与英文范围一致）

本材料仅为参与设计的原版 v3.0.17 本地离线测量，不是独立复验，未修改仓库或
运行 Rust。七个配置各执行 GET/POST/GET 三个全新事务；全部加载成功，URI 和请求头
阶段均返回 1。保留消息的实际顺序、ID、msg、data，以及公开 TX 精确读取。

字面量 `setvar:tx.=apple` 不阻止后续规则或消息。预置 seed=pear 时，后续 &TX
计数仍为一；不预置时为零。空键公开读取不存在，TX 全集合也匹配不到 apple。
非空 fruit 对照则计数为二，集合/键规则均看到 apple。条件规则仅 POST 匹配时
执行动作；GET 不执行动作且继续。最后 GET 未泄漏前一事务状态。

源码显示：字面量空成员进入 Tx_NoDictElement，而 SetVar 的 TX 写入分支只对
Tx_DynamicElement 生效。本结论不推广到动态展开空名，不支持吞掉任意 InvalidName
或放宽公开 Rust 宿主名称验证。其他集合、MATCHED_VAR_NAME、算术/删除均不在范围。
原公开评论最小配置按显示文字转录；旧 artifact 不可获取，未宣称原文件字节相同。
请作者使用本目录同一物理规则和输入文件完成 Rust 前后配对并保存到 Git。
没有产品 unsafe/FFI 改动；实际 Rust 改动的间接 §6.4 影响仍需作者与 Driver 核对。

首轮 Rust 配对材料保存在 `paired-bare-tx/`：六份包含裸 `&TX` 计数目标的配置在
两版 Rust 均于加载时因不支持而失败，因此这些文件没有 Rust 运行时观测；公开评论
最小配置在两版均加载，并显示修复后的有序继续行为。该结果不能代表六项功能兼容。
为满足两端加载的配对条件，设计者正在制作使用受支持命名计数目标 `&TX:<key>` 的
共享物理文件组；新增原版和 Rust 结果将追加保存，不覆盖首轮证据。这些都是作者侧
测量，不是独立复验。
