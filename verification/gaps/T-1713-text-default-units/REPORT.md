# Participating paired measurements — T-1713 / PR #880

Author-side design evidence, NOT independent verification, review, or approval.
No repository edits, dependency changes, or unsafe reachability changes. Only
local offline fruit pass/log transactions; no network, security tests,
interventions, instrumentation or corpus.

## Fixed subjects / successful commands

Old `443e711a08a35476acbd0d7b62dc618a00df8c2e`;
new `8e6908278cbb2750bbe20342241d6004af7ca7f8`.
Native: unchanged public v3.0.17 (original environment.txt / README.md).
Original 43 native controls reused without rerun from artifact
`9642fb70-8710-4b19-bf67-7f7c39d3d826`, archive SHA256
`9dddd23c29516d62ca4a06c4eb2d8bef92e8918d08b8889de16b71186f18ddc2`.

Each revision was exported with `git archive <sha> | tar xf - -C <scratch>`.
Only disposable example source was added. Common client: rust_client.rs,
COMPOSED_CALL substituted with `Engine.load_method_sources_composed(&sources)`
on new; old unused branch reports API absence. No old composed call is claimed.
Both revisions actually execute load_method_sources, load_sources and load.
The latter receives byte-concatenated source strings; other APIs receive units.

Separate successful builds (raw logs in rust-raw/build_old.txt/build_new.txt):

```
cd /tmp/fruit-rust-old
CARGO_TARGET_DIR=/tmp/fruit-target-old RUSTFLAGS='-D warnings' cargo build --locked --offline -p modsec --example fruit_measure
cd /tmp/fruit-rust-new
CARGO_TARGET_DIR=/tmp/fruit-target-new RUSTFLAGS='-D warnings' cargo build --locked --offline -p modsec --example fruit_measure
```

Native build succeeded:
`g++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/fruit-native-extra`.
Actual replay: `./paired_run.py` here and in get-scope/; comparison:
`python3 compare_paired.py > paired-assertions.txt`, exit 0.
Allowlisted Rust versions/configuration/unchanged lock hashes: rust-environment.txt.
No dependencies added; original native license/source/advisory-metadata checks
are in README.md. No new live advisory query or Rust dependency audit performed.
Cargo tests, Clippy, Rust formatting were NOT run: this assignment is measurement,
not acceptance verification. Shell/Python script syntax checks succeeded.

## Measured results

854 actual Rust loads, tabulated in paired-results.tsv. 53 accepted loads ran
159 transactions. Every accepted case's ordered host and retained ID/message/data
matches native, including empty miss and fresh repeat. Rejections are NOT
compatibility passes. No transaction runs after rejected loading.

- Original fixtures use ARGS:fruit: all 61 new composed cases reject. Old and
  new method loaders reject this collection alias (Unsupported: only ordinary
  REQUEST_METHOD or named ARGS_GET rules). General load/load_sources on both
  revisions each accept four single/no-default controls, with equal readbacks.
- get-scope/fixtures is explicitly adapted by byte substitution ARGS:fruit ->
  ARGS_GET:fruit, including descriptive messages. These are NOT original bytes.
  Native and both Rust revisions read the SAME physical adapted files. Native
  actually ran all 61 adapted cases; alias equivalence was not assumed.
- New composed accepts 15 adapted cases: no-default, single lower, single trim;
  and lower/trim, trim/lower, lower/lower as two/many units with shared/path origins.
  Before/between/after groups all reflect both defaults: method and argument
  become pear. Single lower leaves argument ` pear `; single trim yields PEAR,
  discriminating each contribution. Per-rule t:none restores PEAR / ` PEAR `.
  Each hit/miss/fresh yields 12/0/12 records.
- Old method loader rejects the identical two-default files: Unsupported, only
  one phase-1 default across composition. New original method loader retains
  rejection. General loaders retain duplicate rejection too. Combined one-unit
  files reject in new composed and native. Repeated origin labels do not merge
  accepted separate units.
- Native accepts hexEncode and discriminates lower/hex order, trim/hex order,
  and double hex multiplicity. New composed explicitly rejects hex defaults
  (only lowercase/trim). Those properties remain UNMEASURED for Rust composition.
  Lowercase and trim commute and are idempotent: reversing/repeating them cannot
  prove order/multiplicity. General Rust loaders accept single hex controls, so
  this is a composition-route limitation, not absence of hex everywhere.
- Unknown transformation and defaults containing t:none reject explicitly.
  Raw RuleAt path, LoadError kind and display diagnostics are retained. The local
  rule hex supplement rejects at unsupported hex DEFAULTS before evaluation;
  it does not establish local composed hex behavior. Per-rule t:none alone IS
  measured in every accepted group.

Native total 122 case/family outputs: 43 reused + 18 new original-collection
lower/trim cases + 61 newly executed adapted cases. Initial get-scope/rust-raw/run.txt
has an incorrect static console summary '43 originals reused'; that directory
started empty and all 61 native adapted outputs were created. Preserved script
now counts actual cache reuse; original raw output was not rewritten.

## Reproduction / limits

Extract into disposable scratch and run:
`./reproduce_paired.sh /path/to/git-checkout-containing-both-commits`.
Wrapper exports exact revisions, builds --locked --offline with separate targets,
then replays public native and Rust clients. Clean reproduction regenerates ALL
native outputs rather than reuse originals. Wrapper was syntax-checked, not fully
rerun: recorded underlying build/replay/comparison commands actually executed.
No binaries/cache in archive. paired_run.py preserves exact command construction;
compare_paired.py compares actual readbacks, not generated engine answers.

Native processURI uses URI, method, version; Rust Request::with_uri uses method,
URI. Rust has no separate processURI phase return: process_connection and
process_request_headers both return Ok(Continue), native public phase returns 1.
Callbacks and retained messages are separately read. Sequential TX ordinal 0/1/2
is correlation; no timestamps/random IDs compared. No audit sink, body/response
phase, failed-load rollback, concurrency or Safety verification claim.

## 中文摘要

这是参与设计的作者侧实测，不是独立复验、审查或合并意见。比较上述固定旧／
新提交及原版 v3.0.17；临时导出，锁定离线构建成功，独立 target，未改仓库、
依赖或 unsafe。测试、Clippy、Rust 格式检查未运行，不替代验收。

854 次 Rust 加载中 53 次接受，执行 159 个事务；所有接受用例的有序宿主日志及
保留 ID、消息、数据与原生一致，包含命中、未命中和全新重复。拒绝不算兼容。
原始 ARGS:fruit 被 method API 明确拒绝；另存显式 ARGS_GET:fruit 适配夹具，
两端实际读取同一物理文件，原生全部重新实测。新版 composed 接受适配范围
15 组，lower/trim 的两个默认共同作用于前、中、后规则，同来源标签也不合并。
旧版 method 与新版原有加载器仍拒绝两个默认；合并单单元仍拒绝重复声明。
规则 t:none 清除默认；无效默认明确报错，原始强类型诊断保留。

原生 hexEncode 可区分顺序与重复次数；新版 composed 明确拒绝此默认，因此
这些性质不能声称 Rust 已测通过。lower/trim 可交换且幂等，仅靠它们无法证明
顺序／次数。局部 hex 补充在默认检查即拒绝，未测执行。原始原生 43 次未重跑，
新增 79 次；适配脚本初始控制台复用计数文案有误，实际原生 61 次均新建，脚本
已修正，未改原始输出。复现命令、源代码、夹具及结果均保留，无二进制或缓存。
仅离线水果 pass/log，无网络、安全测试、干预或插桩；不覆盖响应、请求体、
审计、失败回滚、并发或 Safety。已执行命令与未完整重跑的包装脚本明确区分。
