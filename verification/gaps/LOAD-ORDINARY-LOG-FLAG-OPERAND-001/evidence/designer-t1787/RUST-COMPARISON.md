# T-1787 same-team author-side comparison (not independent verification)

Before: `f43926d137cc85782bb01aafac6f14892c96fc0b`.
After: `de8859d4d9c3f018406dacc7116128de4d152cc3`.
Native: unchanged public local ModSecurity v3.0.17, original artifact
`ad0e4c92-064e-4abb-ab08-aadac899736a` SHA256
`4bd3915f4f98495836f391545aa9f5e69b7d11c4f2e60706faa5dc0f5bada0fd`.

## Method and results

156 exact archived fixtures restored as data, verified against the original
`fixtures.sha256` before and after use. Both Rust clients read the very same
physical files at `/tmp/flag-evidence/fixtures/*.conf` (symlink to this restored
directory), matching original native absolute paths. These are restored byte-
identical inputs, not a claim of retained inode identity across disposable turns.
No native re-execution. No script/binary from the prior artifact executed.
`native.cpp` is the original executable C++ client source, not an executable file.
Fresh ruleset for each load. All configurations are synthetic offline fruit-label
pass/log declarations; GET /fruit, no bodies, external interactions or traffic.

Each Rust revision: 468 actual loads (156 files x Engine.load, load_with_source,
load_file). All three APIs agree per fixture on acceptance and retained messages.
Native retained 312 loads (text/file), both APIs agree. Per unique file:

| Declarations | Files | Native accept | Before accept | After accept |
|---|---:|---:|---:|---:|
| SecRule | 39 | 21 | 31 | 23 |
| SecAction | 39 | 21 | 31 | 23 |
| SecDefaultAction + SecRule | 39 | 21 | 22 | 22 |
| SecRuleUpdateActionById | 39 | 21 | 25 | 25 |
| Total | 156 | 84 | 109 | 93 |

16 acceptance differences corrected: log/nolog `:feijoa`, `:''`, `: feijoa`
and `: ` suffixes on SecRule and SecAction now reject. Corresponding default/
update cases already rejected before. Empty-colon cases also rejected before.
`rule__log_label.conf` reproduces native reject, before accept + message rule
978101, after reject `LoadError { kind: Syntax, message: "log takes no argument" }`.
No rejected configuration yields a ruleset from the client; no transaction is run
on Err. This client does not test reuse of an earlier ruleset after a failed load.

72 files accepted on all three endpoints have equal ordered rule ID/message/data
observations, including all eight bare log/nolog controls, label-bearing msg and
logdata controls, order controls, and default/update behavior. Execution records
are actual process_request_headers results, not inferred from load success.
Native connection/URI/headers results all 1 for its accepted cases; Rust accepted
cases return Ok(Continue). Native SecAction bare log has no retained message;
SecRule bare log emits a retained empty message; both Rust endpoints reproduce it.
Update label controls retain guava rather than feijoa on both endpoints; no attempt
to change unrelated update metadata behavior.

## Remaining differences (not newly introduced)

49 before vs native load differences; 33 remain after. All 16 changes move toward
native; none move away. Exact files and observations are in comparison.json/csv
and complete raw logs. Remaining 33 unique files:

* 12 native accept / Rust reject: LOG, NOLOG, mixed_log and mixed_nolog on
  rule/action/default (update casing is accepted).
* 8 native reject / Rust accept: space_log and space_nolog (space before colon)
  on all four declarations.
* 8 native reject / Rust accept: trailing_log and trailing_nolog (space before
  closing action-list quote) on all four declarations.
* 4 native reject / Rust accept: bare msg/logdata on rule/action.
* 1 native reject / Rust accept: default__data_empty.conf.

Thus this evidence does NOT establish full grammar parity, broader compatibility,
or Gap closure. Some broader spacing/case/value-arity confidence is missing;
these are concrete unchanged discrepancies, not measurement omissions.
No original public review text was supplied: the preserved local reproduction is
not claimed byte-identical to that original public comment.

## Reproduction, build scope and limits

`reproduce-rust.txt`: exact commands and paths; `flag_observe.rs`: primary client;
`rust-environment.txt`: allowlisted versions, lock hashes, build settings.
Both exact source trees were created by git archive; no repository source edits.
Custom client added only to temporary trees as a cargo example. Offline locked
builds succeeded separately, default dev profile/default features; raw build logs
retained. Executions succeeded separately. Tests, Clippy and formatting were NOT
run: this is measurement, not implementation admission or an independent review.
No new dependencies; existing endpoint lockfiles used unchanged. Source/license
and native provenance remain in original README/provenance. No advisory-clean
claim or security testing. Native source/build unmodified, no instrumentation.

Normalization only for comparison: Rust Option(None) and Some("") both map to the
native empty string because the native public fields are strings. Raw Option
values remain in raw logs. Message ordering and IDs are preserved; no timestamps
or other unpredictable values used. This is not full lifecycle/log-sink parity:
only retained rule messages, load results and request-header return values.

Actual production delta paths: action_list.rs, compile.rs, defaults.rs; no unsafe
edits in that diff. This scratch measurement changes no production object. It is
not independent §6.4 Safety evidence; author/independent assessment must determine
any indirect affected objects from the actual production call graph.

## 中文摘要

这是同一实现团队的补充实测，不是独立复验。原版 v3.0.17 未重跑，复用保留的原始结果。
156 个配置从原存档逐字恢复，前后校验 SHA256；两个 Rust 端点读取同一物理文件与原路径。
每个 Rust 版本通过三个公开接口实际加载 468 次，接口间结果一致。
修复前接受 109 个、修复后接受 93 个、原版接受 84 个。16 个差异得到纠正，没有新引入
的接受/拒绝差异。普通规则带参数 log 的最小反例在修复前接受并记录 978101，修复后以
Syntax 类型错误拒绝；默认与更新声明的对应参数例此前已拒绝。
仍有 33 个原有差异：12 个大小写有效配置被 Rust 拒绝；21 个原版拒绝的空格或 msg/logdata
参数配置被 Rust 接受。详细逐例对照和原始记录全部保留，不宣称完整语法兼容或 Gap 关闭。
72 个双方接受的配置，其消息编号、顺序、正文和数据一致，包括八个裸 log/nolog 控制与
水果标签及动作顺序控制。独立构建和运行成功；未执行测试套件、Clippy 或格式检查。
无产品修改、网络流量、外部目标、插桩或安全测试。记录全部程序源码、命令、版本与局限。
