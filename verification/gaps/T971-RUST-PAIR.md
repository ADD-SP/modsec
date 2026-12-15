# T-971 paired request-body observations

Status: bounded paired regression; not independent verification. Native evidence was collected by participating Designer agent-2320 and is preserved in `evidence/T971-native-request-body-phase-evidence.tar.gz`. Rust observations below were executed against the checked-out public API. Inputs are synthetic fruit labels only.

## Reproduction

* Native v3.0.17: in the supplied reference image, extract the archive and run `./reproduce.sh`; full source, configs, raw outputs, build environment and checker are inside it. Version is pkg-config/runtime 3.0.17; pinned source archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
* Rust: `cargo test --locked -p modsec --test request_body_phase_snapshot`.
* Rust test: `crates/modsec/tests/request_body_phase_snapshot.rs::later_phase_snapshots_match_the_recorded_native_public_api_matrix`.

## Exact paired scope/results

Same body values in both sides: absent, present empty, and `apple` (5 bytes, one chunk). Content type is ordinary `text/plain`. Native requests append after phase 1; Rust transaction input is attached before processing due to the public `Request` API. Full policy uses limit 1024; partial policy uses limit 4 with `ProcessPartial`. At each available Rust stage, rules capture direct `REQUEST_BODY` and `REQUEST_BODY_LENGTH` selector values through `MATCHED_VAR` and separately expand `%{REQUEST_BODY}` in `setvar`, retain each value in TX, then the test reads them through `Transaction::tx_get`. Native logs direct selectors, cardinalities and retained phase snapshots using `m_rulesMessages`; raw data and exact details are in the archive report.

| Observation | Native v3.0.17 | Rust paired regression |
|---|---|---|
| Phase 1 attached ordinary body | body and length expansions empty; later phase-1 snapshots remain empty | direct body selector capture is empty; length capture is empty; caller-owned `request_body()` remains original |
| Phase 2, full `apple` | body `apple`, length `5` | body `apple`, length `5`; retained into phases 3 and 5 |
| Phase 2, limit-4 partial `apple` | inspected body `appl`, length `4`; original caller bytes remain `apple` | existing permanent partial regression asserts `appl` in phase 3 while `request_body()` remains `apple`; new matrix asserts direct captures at phase 2 and retention through phase 3/5 |
| Phase 2 present-empty body | body/length expansions empty; both direct selectors exist, cardinality 1 | body capture empty; length capture is empty |
| Phase 4 | observed in native fixture with explicit benign response content-type/body | deliberately not covered in Rust pair: fixture does not attach response data, so phase-4 execution is not claimed |

Native and Rust phase-1 length scalar values are empty (not decimal `0`), both for direct selection and retained TX snapshots. Native direct selectors exist with cardinality one for absent and present-empty bodies; the paired Rust test asserts empty direct-selector captures and retained snapshots for those cases. Correction to the earlier gap statement: `later_phase_snapshots_match_the_recorded_native_public_api_matrix` does exercise `%{REQUEST_BODY}` scalar expansion (not just `MATCHED_VAR`): it sets `TX.macro_b{phase}` from that macro at every configured phase and asserts the saved phase-1 empty value and each later phase's expected full/partial value. Thus the claim that this public action macro facility cannot expand `%{REQUEST_BODY}` is stale/incorrect for this tested setvar path. This bounded assertion establishes Rust expansion/retention behavior; the native archive's snapshot output is the paired observation. It does not establish unrelated macro contexts or universal compatibility.

The test covers success-stage results and full/partial boundaries, but not Rust append return codes (Rust takes already-formed borrowed request bytes), response variables, JSON/form/multipart/XML origins, access-off, Reject policy, pre-phase-1 append ordering, binary data, other configurations, or error behavior. It uses no sockets, live traffic, real data, or security/vulnerability scenario.

## 中文摘要

本配对记录属于有限范围回归，不是独立验证。原版 v3.0.17 证据由参与设计者采集，原始源码、配置、输出和复现环境保存在上述归档中；Rust 结果由 `cargo test --locked -p modsec --test request_body_phase_snapshot` 测得。仅使用合成水果文本和普通 `text/plain`。完整限制为 1024 字节；`ProcessPartial` 限制为 4 字节。Rust 以公开 `Request` API 预先借用输入；原版夹具则在阶段 1 后追加请求体，因此两端输入时序并非完全相同。

已配对的 Rust 断言覆盖阶段 1、2、3、5（无响应体时不声称阶段 4）、直接变量选择及通过 `MATCHED_VAR` 的保留、`setvar` 中 `%{REQUEST_BODY}` 的标量展开及逐阶段 TX 保留、完整及截断视图，以及原始借用输入不变。阶段 1 的宏快照断言为空；后续阶段断言与完整正文或 `ProcessPartial` 截断正文相符。此前称 Rust 不能扩展该标量宏的陈述不正确，现已更正；结论限于本回归的 `setvar` 路径和合成输入。absent 和 present-empty 均断言直接 `REQUEST_BODY` 选择器发布一个空值并保留快照，与原版观测一致。未覆盖 JSON/form/multipart/XML、响应变量、Reject、关闭访问、二进制输入及其他配置。没有真实数据、流量或安全/漏洞测试。
