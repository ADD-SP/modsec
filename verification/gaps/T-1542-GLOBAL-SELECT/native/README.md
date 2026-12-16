# T-1542 native measurement / 原版实测

This is participating-designer evidence, NOT independent verification or a Rust result.
No repository source was edited. Only benign synthetic offline fruit markers, TX/GLOBAL,
pass/log actions, and the unchanged installed ModSecurity v3.0.17 public C++ API were used.
No instrumentation, network transactions, real data, policy actions, or other collection types.

本材料为参与设计者的原版测量，不是独立复验，也不包含 Rust 结果。未修改仓库源码。
仅用离线合成果实标签、TX/GLOBAL、pass/log 动作和未经修改的 v3.0.17 公开 C++ API；
无插桩、网络事务、真实数据或其他集合类型。

## Reproduce / 复现

Extract this bundle into any scratch directory in `kon-modsec:swarm-v2`.
Run `./run.sh` there. The compiler invocation is in that script. Installed `/usr/local`
public headers/library are resolved by `pkg-config modsecurity` (3.0.17).
For one exact fixture: `./native sequence.conf methods.txt`.
Native calls `processURI("/fruit", method, "1.1")`, then `processRequestHeaders()`.
No connection or body processing is required. Each input method line creates a fresh
transaction; each invocation loads exactly one file once, reusing its RulesSet throughout.
Each separate invocation begins with fresh in-memory collection state.

在镜像内任意临时目录解包后运行 `./run.sh`。单例命令为
`./native sequence.conf methods.txt`。每行方法名创建一个新事务，固定 URI 为 `/fruit`。
单次运行只加载规则一次，复用同一 RulesSet；不同进程独立开始。

## Measured outcomes / 实测结果

- `sequence.conf` + `methods.txt`: accepted 11 rules. All 16 URI/header returns are 1.
  Later scalar TX.observed and retained rule messages show: empty, empty, apple, apple,
  empty, pear, pear, apple, empty, empty, pear, empty, empty, empty, pear, empty.
  This covers initial absence, orchard write/read, distinct berry write/read, switch-back,
  orchard deletion with berry unaffected, omitted selection, missing/empty TX expansion.
- `empty-sequence.conf` + `empty-methods.txt`: accepted 12 rules. All six URI/header
  returns are 1. Values: apple, plum, plum, plum, plum, apple. Crucially, writing plum
  after missing TX.bucket expansion makes it visible to later missing expansion,
  explicit empty expansion, AND NOSELECT (initcol skipped). Therefore observing only
  empty reads cannot establish that missing expansion disables GLOBAL storage.
- `literal-sequence.conf` + `literal-methods.txt`: accepted 18 rules. All nine URI/header
  returns are 1. Values: apple, apple, peach, peach, peach, apricot, apricot, peach, empty.
  A computed orchard write is readable through literal `global=orchard`. Computed
  `fruit-%{TX.bucket}` is readable through literal `fruit-orchard`, distinguishing
  expansion from storing the literal macro text. `Orchard` and `orchard` alias in this
  build; do not infer case-sensitive namespace-byte behavior from distinct lowercase labels.
- `empty-declaration.conf` (`initcol:global=`), `omitted-equals.conf` (`initcol:global`),
  `unterminated-macro.conf`, `empty-macro.conf`, and `missing-rhs-name.conf` reject loading
  (LOAD -1); parser errors are retained in the corresponding `.raw` files.
- `unsupported-macro.conf` is the ordinary missing variable `%{TX.absent}` and is
  accepted (2 rules); all 16 transactions return 1 and log empty values.
- `initial-empty-assignment.conf` records rejected bare `setvar:TX.bucket=`; accepted
  explicit empty expansion instead uses `setvar:TX.bucket=%{TX.absent}`.

`sequence` 的观察值依次为空、空、apple、apple、空、pear、pear、apple、空、空、pear、
空、空、空、pear、空。覆盖独立事务读写、不同标签、切回、删除及邻居不受影响。
`empty-sequence` 的结果为 apple、plum、plum、plum、plum、apple：缺失扩展后写入的 plum
也能被后续缺失、空扩展、未执行 initcol 的事务读到，不能由单纯空读推出“禁用存储”。
`literal-sequence` 证明计算标签与对应字面量标签互读，前缀模板确实扩展。
此构建的 Orchard 与 orchard 互为别名，不支持大小写敏感标签的推断。
空声明、无等号、不完整宏、空宏、缺失宏字段均拒绝加载；具体原始错误保留在 `.raw`。
普通缺失变量 `%{TX.absent}` 可加载；裸空 setvar 赋值则拒绝。

## Observations and limits / 观测与局限

`native.cpp` retains the executable source. `native` is the built executable. `.conf`
and `*methods.txt` are exact inputs; `.raw` contains rule IDs, public return codes,
retained `tx.m_rulesMessages` (m_rule.m_ruleId, m_message, m_data), with message/data
bytes hex encoded, not normalized. `.stderr` preserves default native log output;
`decoded.txt` is a convenience lossless byte rendering (see `decode.py`).
No intervention assertion or hidden internal representation is used. These are
public load/phase/message observations, not a universal statement about persistence
or every template syntax. No Rust source/client/test was run by this native-only assignment.
The author must run the exact files through Rust and record the precise revision and results.

`native.cpp`、可执行文件、规则、输入顺序、原始返回值与消息均保留。消息与数据按字节转十六进制，
无归一化；stderr 为原版默认日志。结论仅限这些输入，不涵盖所有语法与持久化模式。
本任务未运行 Rust 客户端；作者须对同一物理输入记录 Rust 版本和真实结果。

## Provenance / 来源

`environment.txt` records platform/compiler, pkg-config version/flags, ldd, optional
components, original configure invocation, tarball and library SHA-256. Official source
archive hash matches mission Appendix A. Installed and source-build .so hashes match.
The local official LICENSE is Apache-2.0. Official 3.0.17 CHANGES/SECURITY.md were read
for published advisory/source context; GHSA references from the 3.0.17 release notes
are retained in environment.txt. This is not an exhaustive live advisory audit, and no
advisory behavior was tested. No dependencies or Rust lockfile were changed.

环境记录含编译器、组件、配置与源码/动态库哈希。来源与任务指定归档一致，源码构建与安装库哈希一致。
已阅读官方许可证、SECURITY.md 与发布日志中的公告引用；这不是实时完整公告审计，也未测任何公告行为。
无依赖或 Cargo.lock 改动。
