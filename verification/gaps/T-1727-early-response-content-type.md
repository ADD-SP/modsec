# T-1727 — Early response content-type scalar availability

Status: implementation and paired evidence in progress. Scope is the ordinary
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

Regression coverage in `crates/modsec/tests/response_content_type.rs` includes
phase-1 access for an attached scalar, phase-3 behavior, retained-value
interpolation and existing absence/empty/parameterized/case/duplicate-last
controls. `response_content_type_readback.rs` covers ordered borrowed host
readback and typed unsupported-selector errors. Paired 49-case replay and
source-only native provenance/results are being supplied separately; until
that evidence is committed, do not claim complete native parity. Cases that
cannot equate host attachment timing to native `addResponseHeader` timing must
be called out explicitly in that report.

The change is limited to safe Rust request-field projection and does not alter
or indirectly reach FFI/unsafe code.

## 中文

状态：实现及配对证据进行中。范围仅限合成 pass/log 规则中的普通
`RESPONSE_CONTENT_TYPE` 标量；不改变响应体选择、集合投影、检测器或干预行为。

原有 phase 3 readback 约定正确：已附加的响应头对响应阶段规则可见；未附加响应头
与已附加但不含 Content-Type 的响应头集合不同，后者产生空标量。先前关于请求构造时
附加的响应元数据在 phase 1 不可见的测试预期，不能替代对原生宿主时序的测量。在匹配的
早期附加用例中，原版 v3.0.17 的首阶段文本规则可以读取该值。Rust 现仅在早期请求阶段
保留此预载标量；响应头集合和响应协议继续遵守原有阶段门控。处理开始后再附加响应头，
不会影响已经执行的规则。

`crates/modsec/tests/response_content_type.rs` 覆盖 phase 1 已附加标量、phase 3 行为、
保留值插值及既有的 absent/empty/parameterized/case/duplicate-last 控制。
`response_content_type_readback.rs` 覆盖有序借用式宿主 readback 和强类型不支持选择器错误。
49 例配对重放及仅含源码的 native 来源/结果将另行提交；证据提交前不得宣称完整原生兼容。
若宿主附加时序与原生 `addResponseHeader` 时序无法等价，报告必须明确说明。

变更仅涉及安全 Rust 请求字段投影，不修改或间接触及 FFI/unsafe 代码。
