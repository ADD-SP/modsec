# SECRULE-LABEL-INNER-QUOTE-001

## English

- Category: semantic difference, load/parse compatibility.
- Status: corrected in T-2533; independent verification pending; not closed.
- Discovery: public PR #1211 comment 7818807275, Rust integrated version
  4eaf4025fa656b796e1d4a709ef25427e6486f2f. Reproduced before this fix at
  0f389ba454d4e71585332ee991936ebd42269c55.
- Original and minimal cases: separate `msg.conf` and `tag.conf`; same harmless
  one-rule reductions as the public report. All full inputs remain here.
- Expected/observed reference: unmodified ModSecurity 3.0.17 accepts each rule,
  matches PATCH, and retains literal double quotes in message/tag values.
  Rust before the fix rejects both at line 3. See `*.before.stdout` and
  `*.native.stdout`; baseline output was captured through a Cargo-built public
  Rust client in an isolated checkout at the reproduced SHA, not inferred from
  parser internals.
- Root cause: generated statement PEG admitted inner double quotes inside
  single-quoted logdata but not single-quoted msg/tag. Extend that same
  metadata-value grammar alternative; leave action splitting, compilation and
  output projection unchanged. No rule ID, fixture or fruit-specific logic.
- Corrected author comparison: `*.rust.stdout` agrees with `*.native.stdout`
  on admission, matching order/IDs, message/tag/data values, numeric metadata
  and absence of intervention for four fixtures, each PATCH → GET → PATCH.
  Empty native data corresponds to absent Rust data; omitted numeric metadata
  is zero in both. Native URI/header return 1 corresponds to successful Rust
  processing; native no intervention corresponds to Rust Continue.
  `combined.conf` covers neighboring logdata, quoted accuracy/maturity,
  severity and one-character labels; `nested-comma.conf` covers a comma
  *inside* each literal double-quoted label. Numeric values and literal labels
  are compared exactly, without timestamp/log wording comparisons.
- Permanent regressions: `message_logging::quoted_labels` (three tests with
  six individual label variants, short-label/numeric/logdata controls,
  repeated isolated transactions, malformed quote rejection);
  `statement::tests::single_quoted_message_metadata_retains_nested_quotes_and_commas`.
  Existing malformed unquoted nested message tests and numeric-following-message
  regressions remain intact.

Reproduce from the repository root:

```sh
bash verification/gaps/SECRULE-LABEL-INNER-QUOTE-001/run.sh /tmp/t2533-replay
cargo test -p modsec --test message_logging --locked
cargo test -p modsec --lib statement:: --locked
cargo test -p modsec --test target_update single_quoted_logdata --locked
cargo test -p modsec --test phase1 --locked
```

The script builds actual clients from `native.cpp` and `rust.rs`; it creates
then removes a temporary Cargo example. Its output directory must be outside
tracked evidence when checking a new revision. Capture the SHA with the output.
`environment.txt` records versions, inherited configuration, archive/lock
hashes, and identical release-source comparison. No dependencies changed.
Native library is resolved by the image's pkg-config /usr/local configuration;
the runtime string is captured in every native output.

Scope/limits: ordinary offline synthetic pass/log examples through safe public
APIs only, audit disabled; no official inputs, hidden cases, random campaign,
external traffic, instrumentation, or security testing. This is author-side
evidence, not independent confirmation or a claim of complete grammar
compatibility. Exact empty single-quoted msg/tag values were initially tried
as controls, but both engines rejected them; replaced with accepted one-character
controls, not treated as a compatibility gap. Initial standalone rustc linkage
failed in this image's nonstandard artifact layout; no engine observation was
claimed from it. Cargo-built clients above supplied all recorded Rust output.
The initial native client used nonexistent RuleMessage numeric members; corrected
to the existing public RuleWithActions members before retaining native output.

§6.4 impact inventory: zero affected project-written unsafe objects, direct or
indirect. The change only widens safe generated metadata envelope recognition
and passes the unchanged string bytes to existing safe action parsing,
compilation and message projection. It does not alter FFI, detector/header
selection, native arguments, pointer ownership/lifetime or Send/Sync contracts.
This inventory is scoped to this delta, not repository-wide Safety clearance.

## 中文

- 类别：加载/解析兼容性差异。状态：T-2533 已修正，等待独立复验，尚未关闭。
- 来源：PR #1211 公开评论 7818807275，发现版本为
  `4eaf4025fa656b796e1d4a709ef25427e6486f2f`；修复前在
  `0f389ba454d4e71585332ee991936ebd42269c55` 复现。
- `msg.conf`、`tag.conf` 分别保留原始单规则最小反例。原版 3.0.17
  接受并保留消息/标签中的双引号，修复前 Rust 在第 3 行拒绝。
  原因是生成文法仅允许单引号 logdata 内含双引号；现将同一分支扩展至
  msg/tag，不改变动作拆分、编译或输出，不识别特定测试数据。
- `*.before.stdout` 为隔离旧版本真实公开 Rust 客户端输出；
  `*.native.stdout`、`*.rust.stdout` 为双方原始输出。
  四份配置各执行 PATCH → GET → PATCH，对齐接纳、消息顺序/ID、
  消息/标签/数据、数值元数据及无干预结果。原版空数据对应 Rust 缺省数据，
  缺省数值均为零；原版返回 1 表示成功，对应 Rust 成功继续。
  combined 配置覆盖邻接 logdata、数值和单字符标签；nested-comma
  配置覆盖内层双引号中的逗号。永久回归保留错误语法与既有数值用例。
- 复现命令与环境文件见英文部分；脚本临时创建 Cargo 示例并在退出时移除，
  新输出须写到仓库外并记录完整 SHA。依赖未变。
- 仅本地普通合成 pass/log 公开接口测试，审计关闭；不涉及官方/隐藏输入、
  随机验证、外部流量、插桩或安全测试。作者对照不替代独立复验，也不证明
  全部文法兼容。最初空标签对照双方均拒绝，故改用单字符接纳对照；
  初次 rustc 链接失败和原版客户端字段编译错误均已纠正，未当作引擎结果。
- §6.4：此变更直接或间接影响的项目 unsafe 对象为零；仅调整安全元数据
  包络识别，原字节传给原有安全解析及消息输出。不改变 FFI、原生参数、
  指针所有权/生命周期或 Send/Sync 契约；不代表全仓库安全结论。
