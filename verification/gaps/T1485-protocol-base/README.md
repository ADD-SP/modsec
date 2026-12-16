# T-1485 ordinary protocol measurement (author-side design evidence)

## Scope and provenance / 范围与来源

Rust task workspace.base: `70cf298d8be1ca43b099c1c58a24404cdd14cdef`.
Detached temporary worktree; product tracked files unchanged. Only a temporary example was added.
Native reference: unchanged installed `/usr/local` ModSecurity v3.0.17, C++17 public API,
confirmed by pkg-config and runtime `whoAmI`; release archive hash in environment.txt.
No product/lock/dependency edits, PR, instrumentation, network transactions, URI rewriting,
header interpretation changes, or unsafe Rust. The labels are ordinary local HTTP version strings.
Advisory metadata HTTPS queries are source/dependency review only, not traffic tests.

Rust 使用任务 workspace.base 的固定提交；临时分离工作树只增加示例，产品受跟踪文件未改。
基准为已安装且未修改的 v3.0.17，通过公开 C++17 API 调用，并核对 pkg-config 与运行时版本。
未修改产品、锁文件或依赖，无 PR、插桩、网络事务或 URI/请求头规则变更。
本记录是参与设计方证据，不能代替独立复验。

## Actual observations / 实测结果

Both clients load the SAME physical `rules.conf` and `labels.tsv` files, once per client,
reusing the compiled rules across successive transactions. Fields: label, protocol bytes,
method, explicit host request-line (dash means not supplied).

| Input | Rust direct protocol | Rust TX/msg/logdata protocol | Rust composed line suffix | Native protocol / line suffix |
|---|---|---|---|---|
| `1.1` | `HTTP/1.1` | `HTTP/1.1` | `HTTP/1.1` | `HTTP/1.1` / `HTTP/1.1` |
| `1.0` | `HTTP/1.0` | `HTTP/1.0` | `HTTP/1.0` | `HTTP/1.0` / `HTTP/1.0` |
| `HTTP/1.1` | `HTTP/1.1` | `HTTP/HTTP/1.1` | `HTTP/1.1` | `HTTP/HTTP/1.1` / `HTTP/HTTP/1.1` |
| `HTTP/1.0` | `HTTP/1.0` | `HTTP/HTTP/1.0` | `HTTP/1.0` | `HTTP/HTTP/1.0` / `HTTP/HTTP/1.0` |

Direct values are distinguished by ordinary @streq rules; TX values are public host reads;
msg/logdata and phase-2 replay are preserved verbatim in stdout. Numeric cases' rule ID,
message and logdata sequences are identical. Phase1/phase2 succeed on both clients.
The POST middle control does not produce the GET rule message; following GET repeats the
original result. Explicit Rust request line remains `GET /explicit HTTP/1.0` verbatim.
Absent Rust protocol causes `MissingVariable("REQUEST_PROTOCOL")` in the first SecAction,
no TX values, then `PreviousExecutionFailed` in phase2. Native has no equivalent omitted
processURI version or explicit line input in this harness: those two cases are explicitly skipped.
The missing result applies to this macro-bearing ruleset, not every use of missing protocol.
Rust assertions check the protocol and explicit-line getters point into the caller-owned
labels buffer. This is a real borrowed input through phases; no deep zero-allocation or
cross-thread safety claim is made.

两端读取同一物理规则文件和标签文件。数字版本 `1.1`、`1.0` 的直接匹配、普通 TX、
消息、logdata、REQUEST_LINE 与 phase1/phase2 顺序一致。POST 中间事务和后续 GET
未见事务状态泄漏。Rust 显式完整请求行保持原样。缺少协议时，本含宏规则集首先报
MissingVariable，随后第二阶段报 PreviousExecutionFailed；此结论不能推广到所有缺值规则。
借用指针断言通过，未声称证明全部零分配或跨线程安全。

## §5.5 record / §5.5 记录

Stable local evidence ID: `T1485-PROTOCOL-BASE-01`; status: investigated, split conclusions.
Discovery SHA: `70cf298d8be1ca43b099c1c58a24404cdd14cdef`.

1. **Excluded numeric compatibility defect**: same numeric version bytes produce identical
   applicable measured observations. Preserve as exclusion evidence and regression controls;
   do not change numeric behavior in response to a presumed doubled-prefix defect.
2. **Confirmed Rust host-convenience inconsistency**: prefixed host protocol bytes are
   normalized by direct REQUEST_PROTOCOL and composed REQUEST_LINE, but not ordinary
   REQUEST_PROTOCOL macro expansion (TX, msg, logdata). Root cause observed in
   `variables.rs` prefix stripping versus `state.rs` unconditional prefix append.
   Public `with_protocol` rustdoc accepts protocol/version bytes; public audit example uses
   `HTTP/1.1`, and direct readers already support that spelling. Recommended author scope:
   clarify host convenience and reconcile readers, preserving numeric composition.
3. **Not native compatibility evidence for prefixed values**: upstream processURI documents
   `http_version` as `1.0`, `1.1`, `2.0` and prepends `HTTP/` verbatim. Same prefixed bytes
   were recorded on both sides, NOT substituted numeric native input. These observations
   characterize host-contract differences; no claim of native prefixed-input parity is made.

稳定证据号如上；状态为已调查并拆分结论：数字输入的兼容性缺陷已在实测范围排除；
Rust 前缀便利写法的多个读取路径确有不一致，根因是变量读取去前缀而宏读取无条件追加。
原版 processURI 的文档输入为数字版本。前缀值两端实测均保留同样字节，绝不以 Rust 前缀
和原版数字这种不等输入声称兼容。此处应作为宿主便利契约问题处理，而非数字原版反例。
实现修复、永久回归和独立复验由作者后续记录，本证据不关闭尚未修复的便利写法问题。

## Commands, checks and limitations / 命令、检查与边界

Reproduce on an available checkout containing the recorded base:

```sh
bash reproduce.sh /workspace
```

The script creates a detached worktree, copies protocol.rs into an ephemeral example,
runs `cargo run --locked -p modsec --example t1485_measure -- RULES LABELS`, compiles
protocol.cc with `g++ -std=c++17 -Wall -Wextra $(pkg-config --cflags --libs modsecurity)`,
runs the installed native reference, then runs check_observations.py. Raw outputs retained.
The latter script asserts current BASE behavior, including the inconsistency; it is NOT a
fixed-engine acceptance test. protocol.rs itself also contains public Rust API assertions.

Separate actual outcomes on the recorded revision, default dev configuration:
- Rust example build/run with assertions: exit 0; eight cases ran.
- Native C++17 harness build: exit 0, no compiler diagnostics.
- Native run: exit 0; six paired cases, two declared host-only skips.
- Observation checks: exit 0; four numeric paired, two prefixed characterization, two host-only.
- `rustfmt +nightly --edition 2024 --check protocol.rs`: exit 0 (temporary source only).
- Clippy, cargo test, workspace build, Miri, coverage: not run; not claimed.

原始输出和配置均保留；Rust 示例内含公开 API 断言。检查脚本断言的是基线现状，
包括已确认的不一致，不是修复版本验收测试。构建、运行、观测断言及格式检查分别记录，
未运行 Clippy、cargo test、工作区构建、Miri 或覆盖率，不以其他步骤替代。

Dependencies unchanged and original Cargo.lock retained. License/source review used locked
cargo metadata (dependencies.tsv); licenses reported are permissive MIT/Apache-2.0 variants, Unicode-3.0, and Unlicense OR MIT.
Native reference source LICENSE is Apache-2.0 (native-license.txt). Read-only GitHub published
advisory queries for all 38 registry package exact versions returned 0 advisory entries at
recorded time (advisory-check.json). This is a database observation, not a security assurance;
non-Rust native libraries were not comprehensively audited. No new release-age admission
was necessary: no dependency changes. Neither cargo audit nor cargo deny was required/run.

依赖和锁文件未变。已检查元数据中的许可证与来源，并查询全部 38 个已锁注册表版本的
已发布公告，查询结果均无条目；这不是安全证明，未全面审计原生依赖。未引入或升级依赖，
因此没有新增版本准入判断；cargo audit 与 cargo deny 未要求亦未运行。

## Author implementation / 作者修复记录

On the task PR revision, `state.rs` REQUEST_PROTOCOL macro interpolation now removes one
leading `HTTP/` before adding the canonical prefix, matching the direct variable and
REQUEST_LINE readers. This fixes the confirmed Rust convenience-form inconsistency; it does
not change numeric values or claim parity for prefixed inputs against native's numeric-only
`processURI` argument. The permanent request-protocol regression now covers both numeric
and prefixed protocol bytes through a TX macro assignment and subsequent rule match. The
paired source clients and raw observations above remain BASE evidence and are not relabeled
as measurements of this fix. The same-file native numeric controls, borrowed bytes,
explicit-line precedence, absent-protocol behavior, phase order and request isolation remain
in the preserved test/evidence scope.

本提交在 `state.rs` 的 REQUEST_PROTOCOL 宏插值中，追加规范前缀前去掉至多一个已有的
`HTTP/`，使其与直接变量及 REQUEST_LINE 读取一致。该修复针对已确认的 Rust 宿主便利写法
不一致；不改变数字版本行为，也不声称与原生只接受数字版本的 `processURI` 输入相同。
永久回归测试通过 TX 宏赋值和后续规则匹配，覆盖数字与带前缀协议字节。上文成对客户端及
原始观测仍是基线证据，并未冒充修复后的测量。相同物理文件上的原生数字控制、借用字节、
显式请求行优先级、缺失协议行为、阶段顺序与请求隔离均保留在证据和测试范围内。
