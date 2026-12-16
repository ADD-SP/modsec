# T-1698 participating-design paired measurements

This combines the native design evidence with the author-side Rust half requested
by Driver. It is NOT independent verification. No primary repository edits,
instrumentation, private helpers, extensions, traffic, interventions, credentials,
or security testing. All inputs are ordinary inert synthetic fruit pass/log cases.

## Exact subjects and reproduction

Task T-1698 `get_task.workspace.base` was verified as
`63cd645f76700a19b2e228406216653e611689d5` (prior).
`read_pr(875).head` was verified as
`dd97032b62b3e55b0470a334081f8a21de8f07b5` (corrected).
These are not inferred from moving default main. Actual `git rev-parse HEAD`
values appear in `paired/raw/{prior,fixed}-revision.txt`.

Extract this archive to `/tmp/tx-pair` (the paths below are the measured paths).
From an existing local Git repository containing those commits, recreate scratch
worktrees (do not use the primary task checkout for temporary source edits):

```sh
git -C /workspace worktree add --detach /tmp/tx-prior 63cd645f76700a19b2e228406216653e611689d5
git -C /workspace worktree add --detach /tmp/tx-fixed dd97032b62b3e55b0470a334081f8a21de8f07b5
cd /tmp/tx-pair
./paired/run-rust.sh
(cd t1698-native && ./run.sh && python3 check_observations.py)
python3 paired/compare.py
```

`paired/run-rust.sh` copies only the temporary executable public-API example into
the two scratch worktrees. It checks each actual HEAD, uses SEPARATE target dirs
`/tmp/tx-target-prior` and `/tmp/tx-target-fixed`, and runs
`cargo run --offline --locked -p modsec --example t1698_pair -- RULES INPUT`
for each exact file. `paired/raw/commands.txt` retains expanded Rust commands.
The native command is retained in `t1698-native/run.sh`, builds with public
installed v3.0.17 headers/library, and consumes the SAME physical configuration
paths under `/tmp/tx-pair/t1698-native/fixtures` and the SAME `transactions.txt`.
All three subjects read each complete file unchanged; no directives are stripped.
The original native observations were re-executed here to establish shared
physical-file use, not merely equivalent generated strings.

Input: GET /fruit 1.1, POST /fruit 1.1, GET /fruit 1.1, in that order.
One rules load per config, fresh transaction per input. Configurations are
self-contained, `SecRuleEngine On`, ordinary phase 1 pass/log only. Native calls
`processURI(uri, method, version)` then `processRequestHeaders()`. Rust constructs
`Request::with_uri(method, uri).with_protocol(version)` then a fresh transaction
and calls `process_request_headers()`. Rust has no separate processURI call or
return; this API difference is explicit, not normalized as a measured return.
No other phases are requested on either side.

## Outcomes and important limit

Native: 7/7 load; all 21 transactions have URI/header returns 1. Seeded counts,
nonempty controls, action/conditional matches/misses and fresh-state readbacks
are retained in `t1698-native/raw/*.stdout` and its README.

**Both pinned Rust revisions reject SIX of the exact same seven configurations
at load**, with `LoadError.kind=Unsupported`, message `unsupported count target`
for bare `&TX`. Thus neither Rust revision reaches any transaction for those six
cases. This is a real observed load incompatibility, not an omitted command,
successful test, or evidence of runtime agreement. These files are action-empty,
action-named, action-no-assignment, conditional-empty, conditional-named and
minimal-empty. No fixture was weakened to bypass the error. Their seeded counts,
conditional controls and downstream Rust runtime readbacks remain UNMEASURED at
these exact revisions. Author and Driver were informed directly.

The seventh file, `public-7764104556-empty.conf`, loads in all subjects:

| Subject | Each GET/POST/GET header result | Ordered retained ID/msg/data |
|---|---|---|
| Native v3.0.17 | 1 | 916980/candidate/empty, 916981/continued/empty |
| Prior 63cd645f... | Err(State(InvalidName(""))) | none |
| Corrected dd97032b... | Ok(Continue) | exactly native pair |

Fresh and post-header named host readbacks `fruit` and `seed` are absent on both
Rust revisions for this minimal file. Empty host names `""` and `"TX."` return
`InvalidName("")` before and after on BOTH revisions. These typed Rust host API
errors are preserved in full, **never equated with native empty-key absence**.
Public rule count/readback observations on native establish the storage
interpretation within their measured scope; corrected Rust's no-storage claim
cannot be independently inferred from the six rejected files in this run.
No public Rust TX enumeration API is used or emulated with private state.

`paired/normalized.json` preserves each load, transaction order, actual header
result, ordered ID/msg/data and all host-readback lines. Normalization only parses
ASCII text fields and projects the differing success result conventions as
continuation when comparing the minimal case. Raw outputs remain intact;
unsupported loads and API-validation differences are not erased. There are no
non-deterministic labels to normalize. `compare.py` asserts both load rejection
and the measured minimal difference/correction, not an engine-wide pass.

## Sources, environment, build and check ledger

Exact executable sources: `t1698-native/native.cpp`, `paired/t1698_pair.rs`.
Exact inputs: the seven `.conf` and single transactions file. Reference source
provenance, unchanged public v3.0.17 source excerpts/license/advisory-metadata
inspection and original boundary notes remain in `t1698-native/README.md` and
`source/`. Original official tar digest was checked there against Appendix A.
No library source was modified. Focused Rust source snapshots (evaluate/state/
fields), Cargo manifests and Cargo.lock are retained for both pinned subjects
under `paired/rust-source`; the complete source is the exact Git revision above.
No dependency or lockfile change. Use those full Git trees for rebuilding.

Only allowlisted compiler/package versions, date/architecture, LANG/LC_ALL/TZ,
selected build features, flags and fixture/library hashes are retained. No full
environment or cache/credential settings were collected. No network used.
Known-advisory/license/source inspection is bounded as described in the native
README; no new dependency admission or audit/deny gate is involved.

Build: initial temporary Rust example failed E0107 (one missing Transaction
lifetime); failed source and stderr retained. Fixed to two lifetimes; builds on
both subjects succeeded. First loop then stopped on an actual &TX load rejection;
final script records every per-config status and continues explicitly to collect
ALL seven inputs, not suppress errors. Six exit=1 on each revision denote load
rejection, not build failure. Minimal example exits=0 even on prior because the
client intentionally records the phase Result and retained messages without
propagating that Result; the runtime error is still explicit. Cargo stderr includes
successful build/run records; `exit-status.txt` records all 14 final invocations.
Native rebuild, all 7 runs and native observational checks succeeded. Temporary
example compilation and executions only: no cargo test, Clippy, formatting or
coverage was requested/run here. No inferred reuse of the author's test results.

No product FFI/unsafe changes, no new direct §6.4 object. Actual implementation's
indirect impact remains the author/Driver's responsibility. This measurement
cannot establish all compatibility, other collections, dynamic empty names,
arithmetic/unset, later phases, persistence, concurrency or audit-file behavior.
No security testing or advisory reproduction. Source-only archive excludes
compiled executables and target directories.

## 中文摘要

本材料是参与设计者的原版与作者侧 Rust 配对测量，不是独立复验；主仓库未修改。
严格使用任务基线 63cd645f... 和已发布头 dd97032b...，两个独立编译目录。原版及
两份 Rust 读取同一物理目录的七份完整配置和同一 GET/POST/GET 输入，无删改指令。

原版七份全部加载，21 个事务 URI/请求头返回均为 1。两份 Rust 均在六个含裸
`&TX` 的配置加载时明确报 Unsupported，未执行事务，不能声称这些计数、条件命中/
未命中、非空对照的 Rust 运行时已完成或兼容。完整失败输出保留并已通知作者及
Driver，不通过弱化配置绕过。第七份公开评论最小配置在三端均加载；基线每个事务
报 InvalidName 且无消息，修正后每个事务 Continue 且两个 ID/msg/data 顺序与原版
相同。Rust 空宿主名读取在两版均保留强类型 InvalidName，不等同原版空键不存在。

保留源程序、原始/规范化输出、命令、锁文件、固定源码版本及非敏感允许项环境。
初次临时例程生命周期编译错误已修正并保留。未运行测试套件、Clippy、格式或覆盖率，
没有产品 FFI/unsafe 修改。其余范围和限制与英文一致，不宣称引擎整体兼容。
