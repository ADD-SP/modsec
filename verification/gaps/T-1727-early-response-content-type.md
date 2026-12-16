# T-1727 — Early response content-type scalar availability

Status: implementation landed; author-side paired replay reports results below.
Independent confirmation remains pending. Scope is the ordinary
`RESPONSE_CONTENT_TYPE` scalar on synthetic pass/log rules; no body selection,
collection projection, detector, or intervention behavior is changed.

The pre-existing phase-3 readback contract was correct: an attached response
header is visible to response-phase rules, while an absent attachment remains
distinct from an attached header set with no Content-Type (the latter yields
the empty scalar). The earlier test expectation that response metadata attached
at request construction should be unavailable to phase 1 was not an acceptable
proxy for native host timing. In the matched early-attachment case native
v3.0.17 can read the value in its first-stage text rules. Rust now preserves
only this preloaded scalar across early request phases; response-header
collections and response protocol retain their existing phase gates. Attaching
headers after processing begins remains ineffective for already-run rules.

The participating native measurement ran 49 ordered synthetic transactions
with one loaded ruleset. Native v3.0.17 accepted the 40-rule config and all
lifecycle calls. Nonempty labels attached before phase 1 were visible in
phases 1, 2, 3 and 5. Labels attached between phases 1/2 were empty in phase 1
and visible thereafter; labels attached after phase 2 became visible in phase
3. Scalar values, per-phase TX copies and retained messages were read through
the public API; fresh transactions showed no leakage. Exact fixtures, commands,
physical rules and inputs, raw results, normalized readbacks and limitations
are in `verification/T-1727/`. The native harness uses ordered
`addResponseHeader` calls and has no atomic attach-empty operation, so it
cannot resolve Rust's distinct host `None` versus attached-empty semantics.

The participating designer reports a paired replay of 49 identical cases
against the genuine parent and corrected Rust revisions using separate locked
offline targets. Before correction, 20 early nonempty cases differed in
retained rule records/TX; after correction, zero rule-record/TX differences
remained at captured stages. Sixty host-presence differences (native null vs
Rust present-empty) remain; these are non-equivalent host projections and are
not claimed as parity. Preserve the pending paired report/source provenance
with the fixture evidence. This is author evidence, not independent §5.5
verification.

Regression coverage in `crates/modsec/tests/response_content_type.rs` includes
phase-1 access for an attached scalar, phase-3 behavior, retained-value
interpolation and absence/empty/parameterized/case/duplicate-last controls.
`response_content_type_readback.rs` covers ordered borrowed host readback and
typed unsupported-selector errors. Cases that cannot equate host attachment
timing to native timing are explicitly out of scope. The change is limited to
safe Rust request-field projection and does not alter or indirectly reach
FFI/unsafe code.

## 中文

状态：实现已提交；参与设计成员的作者配对重放结果如下，仍待独立确认。范围仅限合成
pass/log 规则中的普通 `RESPONSE_CONTENT_TYPE` 标量；不改变响应体选择、集合投影、
检测器或干预行为。

原有 phase 3 readback 约定正确：已附加的响应头对响应阶段规则可见；未附加响应头与已附加
但不含 Content-Type 的响应头集合不同，后者产生空标量。先前关于请求构造时附加的响应元数据
在 phase 1 不可见的预期，不能替代对原生宿主时序的测量。在匹配的早期附加用例中，原版
v3.0.17 的首阶段文本规则可以读取该值。Rust 现仅在早期请求阶段保留此预载标量；响应头集合
和响应协议继续遵守原有阶段门控。处理开始后再附加响应头，不会影响已经执行的规则。

参与设计成员以同一规则集执行 49 个有序合成事务。原版 v3.0.17 接受 40 条规则，所有
生命周期调用均成功。phase 1 前附加的非空标记在 phase 1、2、3、5 可见；phase 1 与 2 之间
附加时，phase 1 为空，随后可见；phase 2 后附加则从 phase 3 可见。通过公开 API 读取标量、
各 phase 的 TX 副本和后续阶段保留的消息；新事务无状态泄漏。精确夹具、命令、物理规则和输入、
raw 结果、规范化 readback 及局限位于 `verification/T-1727/`。native 客户端使用有序
`addResponseHeader`，没有原子附加空集合接口，因此无法判断 Rust 宿主 `None` 和已附加空
集合的差异。

参与设计成员报告使用同样的 49 个用例、分别锁定的离线 target，对比真实父提交和修正后的 Rust。
修正前 20 个早期非空用例的保留规则记录/TX 不同；修正后已捕获阶段的此类差异为零。另有
60 个宿主存在性差异（native null，Rust present-empty），属于不等价宿主投影，不宣称兼容。
配对报告及来源证据应与夹具共同保存。此为作者证据，并非独立 §5.5 复验。

`crates/modsec/tests/response_content_type.rs` 覆盖 phase 1 已附加标量、phase 3 行为、
保留值插值及 absent/empty/parameterized/case/duplicate-last 控制。
`response_content_type_readback.rs` 覆盖有序借用式宿主 readback 和强类型不支持选择器错误。
无法等价宿主附加时序与 native 时序的用例不作结论。此变更仅涉及安全 Rust 请求字段投影，
不修改或间接触及 FFI/unsafe 代码。
