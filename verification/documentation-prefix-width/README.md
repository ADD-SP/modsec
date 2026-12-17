# Documentation-prefix width: load-only evidence / 仅加载证据

## English

T-2548, FAST §§1/5.5, discovery: public PR #1223 comment #7819738114.
The original integration observation was on `38e263ebe1d25c0c4ece2cc1f01225ca5fb36467`;
its immutable source/output artifact is `5e25a194-99ff-4153-9a2c-08742a6aa032`.
This new author reproduction records baseline `2eeabec627cc0abfd80c99859902b1dd18b4c5ad`
in `rust-before.out` and the fixing tree in `rust-after.out`; `native.out`
is unchanged v3.0.17. The evidence files are versioned alongside the fix.
All 11 lines use inert documentation numeric strings, the same synthetic
pass/log rule and no transactions, networking, resolution or instrumentation.
`component` is actual initializer success, not evaluation or public admission.
`public` is RulesSet.load / Engine.load success. Outputs are raw, not normalized.

The full rule is assembled in the two retained clients; the minimal discrepancy
is the first line of cases.txt. Six full-width spellings plus two list placements
previously admitted on Rust only. Three adjacent controls admit on both.
Now every line agrees on both observations. No claim of complete operator parity,
official-suite coverage, runtime behavior, or security significance.

Root cause: released `src/utils/msc_tree.cc::TreeAddIP` only removes the slash
suffix for IPv6 when the parsed length differs from 128. The unchanged suffix
makes inet_pton reject an explicit 128. Plain literals still succeed. The fix
rejects parsed IPv6 full width generally, not a particular literal or ID.
Other syntax remains unchanged; this does not broaden Rust's numeric parser
to all upstream atoi syntax. Ordinary zero/error-path controls remain unchanged.
Public compilation still rejects initialization errors; component replay still
retains only entries inserted before the first failure, as in #1223.

Reproduce from repository root: `sh verification/documentation-prefix-width/reproduce.sh`.
The standalone lock is the repository lock plus the client package, with no
new dependency versions. Baseline used the identical client against baseline
sources. The script compares current public/component results to native, not to
a hardcoded expected file. Existing regression suites must additionally pass.

Allowlisted provenance: release archive SHA-256
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`;
pkg-config and runtime 3.0.17; installed library byte-matches release source build.
Four relevant source files (ip_match.cc, operator.cc, msc_tree.cc, ip_tree.cc)
byte-match the archive. No source modifications. g++ 14.2.0; rustc 1.100.1
(20ddd0171 2026-11-25); rustfmt 1.12.0-nightly (cb1dc3302d 2026-12-11).
Cargo inherits build flags; no overrides. Directed author evidence is not
independent verification. Build, regression, formatting and Clippy results
are tracked separately in the PR / exact-head job evidence.

§6.4 inventory: no new or modified unsafe/FFI functions or impls. The changed
safe initializer parses std::net values and stores them in a Vec; its evaluator
uses safe integer masks. Rejection returns before insertion. No FFI contracts,
resource lifetime, trait guarantees or indirect unsafe objects change.
No dependencies, lock versions, production FFI or parser generators change.

## 中文

T-2548，快速阶段 §§1/5.5。来源是公开 PR #1223 评论 #7819738114；
原集成版本及不可变证据编号见上文。新证据保存基线
`2eeabec627cc0abfd80c99859902b1dd18b4c5ad` 的 rust-before.out、
修复树的 rust-after.out，以及未修改的 v3.0.17 的 native.out。
11 行均为文档范围数字文本及同一合成 pass/log 规则，仅加载：
无事务、网络、解析域名或插桩。component 是真实初始化成功状态，
不是求值或公开加载；public 是公开加载状态。原始输出未经规范化。

六种显式全宽写法及两种列表位置此前仅 Rust 接受；三个相邻对照双方接受。
修复后两种观察全部一致。上游仅在 IPv6 长度不等于 128 时移除斜杠后缀，
显式全宽因此被 inet_pton 拒绝；无后缀字面量仍接受。
修复按数值长度及地址类型处理，不识别测试字符串或 ID，
不扩展其他数字语法。原有零值及错误路径不变。
公开编译仍拒绝初始化错误；组件入口仍保留失败前插入的项，
与 #1223 的公开/组件区别保持一致。

复现命令、版本、哈希及源码核对范围见上文；脚本比较当前两端实际结果，
未用固定结果替代。客户端锁文件没有新增依赖版本，Cargo 使用继承标志。
此为作者定向证据，不替代独立复验，也不宣称完整兼容、官方测试覆盖、
运行期行为或安全意义。构建、回归、格式及 Clippy 在 PR 中分别记录。
§6.4 无直接或间接受影响的 unsafe/FFI 对象；仅安全初始化的返回条件改变，
未改依赖、生命周期或 trait 保证。
