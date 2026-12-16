# RESPONSE-EMPTY-SCALARS-001 — initialized empty response scalars

Category: semantic difference. Scope: scalar `RESPONSE_STATUS`/`STATUS`/`STATUS_LINE`, `RESPONSE_PROTOCOL`, and `RESPONSE_CONTENT_TYPE` candidates only. Status: fixed in this PR; Rust regressions pass; independent review/verification pending. Discovery checkout: `0ff2c3f902025d217b8590e7a9e4e11b67fc43a7` (mounted base; not the PR SHA).

## Original and minimal rules

The complete shared native original is `rules.conf` (44 rules/actions; SHA-256 `e823aab64312880e5adf63b99faf1113d7aabf66622572a1bed4703b10238a06`); reduced `minimal.conf` (SHA-256 `53d43ab548ba6765b833fb7584df7b78082ff698b1d9f90c35b1d3fe3fefe93b`) contains three direct empty tests. `native.cpp`, `commands.sh`, `environment.txt`, `hashes.txt`, `assertions.out`, `raw.out`, `minimal.out`, stderr, and the rejected syntax control are retained alongside this report. The native source/archive provenance and Apache-2.0 source license are in `REPORT.md` and `environment.txt`. Native evidence artifact: `T-1404-native-pre-response-final.tar.gz`, SHA-256 `eda2c2e85d3fe68456d43071a99299aa4ffcb0f81fedc2d8cf9dada5254b4344`.

The Rust-side permanent paired client is `../..`'s `crates/modsec/tests/setvar_response_macros.rs` and `crates/modsec/tests/response_content_type.rs`; the exact engine source revision is the PR head recorded in its GitHub receipt. These tests exercise direct predicates, TX assignment then readback, absent and supplied content type, future response attachment at request phase, and fresh transactions. Native fixture's ordinary synthetic requests are POST `/fruit`, Host `fruit.invalid`; its three independent transactions are absent Content-Type, ordinary `text/plain; charset=utf-8`, then absent again. No actual network traffic is used.

## Results

Native v3.0.17 C++17, unmodified, loaded all 44 rules. Native exact observations are in `REPORT.md` and raw output. Request phase: the three empty direct predicates and TX readers matched, with delimited empty values `<>`; future response status/protocol did not match. Phase 3: attached 201 and HTTP/1.1 direct and TX positive controls matched. Absent Content-Type matched direct and assigned empty predicates; supplied ordinary content type matched normal `text/plain` controls. The fresh absent transaction repeated the first absent result. The retained request-phase log entries stayed unchanged when phase 3 appended its entries.

Rust pre-fix failure: `cargo test -p modsec --test setvar_response_macros --locked` reported `response_status_and_protocol_empty_scalars_match_direct_and_assigned_predicates` failed (`tx_get("status")` was `None`, expected `Some([])`). This establishes an observed empty-candidate mismatch rather than an expectation-only change. The fix makes absent response scalars a single empty candidate and preserves phase gating (including response protocol's request-phase empty candidate). Existing positive/missing TX assignment tests remain intact. Existing `response_content_type_is_available_in_runtime_macro_operands` formerly expected absent empty regex to continue; this was replaced after native observation with the explicit matching empty-scalar outcome (rule 53706, status 456).

## Reproduction

Native: run `bash commands.sh` from this directory in the documented supplied v3.0.17 environment; then run the preserved `assert_results.py` from the archive, and run the minimal client using `./native minimal.conf`. Native client uses `g++ -std=c++17 -Wall -Wextra` and installed `pkg-config` flags; no production dependency is added.

Rust scoped commands at PR head:

```sh
cargo test -p modsec --test setvar_response_macros --locked
cargo test -p modsec --test response_content_type --locked
```

The paired evidence is bounded: native used `@rx ^$` because native rejects the empty-operand `@streq ` control (rejected fixture/output retained). It does not establish behavior for empty attached protocol, alternate status values, body, MIME/size selection, multiple Content-Type headers, or unrelated variables. No policy, host `Option`, request semantics, body macro #1398, MIME/size, multiple-header selection, or other variables are changed. This is not a whole-engine compatibility claim. Rust `@rx ^$` tests and Rust/native C++ physical-fixture executions are represented separately; there is no claim that the native 44-rule file was run verbatim through Rust.

## 中文摘要

类别：语义差异。范围仅为 `RESPONSE_STATUS`/`STATUS`/`STATUS_LINE`、`RESPONSE_PROTOCOL` 与 `RESPONSE_CONTENT_TYPE` 标量候选。状态：本 PR 修复；Rust 回归已通过；等待独立审查和复验。发现基线为 `0ff2c3f902025d217b8590e7a9e4e11b67fc43a7`，不是 PR SHA。

完整原版配置为 `rules.conf`，精简配置为 `minimal.conf`；C++17 客户端、命令、环境、SHA、断言和原始输出均在本目录。原版未修改的 v3.0.17 加载 44 项。相同普通合成请求 `/fruit`、Host `fruit.invalid` 下，阶段 1 三个直接空值谓词和 TX 读回均命中，日志分隔值为 `<>`，未来响应值不泄漏。阶段 3 的状态 201、协议 HTTP/1.1 正常值直接及 TX 测试均命中；缺失 Content-Type 命中空值测试，普通 `text/plain; charset=utf-8` 命中 `text/plain` 测试；新的事务重现缺失结果，旧阶段日志保持原序和数据。

Rust 修复前 `cargo test -p modsec --test setvar_response_macros --locked` 实际失败：缺失状态的 `tx_get` 为 `None` 而预期初始化空值。现将缺失响应标量建模为一个空候选，并保留阶段可见性。既有正常值和事务隔离测试保留。原版拒绝无操作数 `@streq `，故使用普通 `@rx ^$`；失败配置和输出也保留。范围不涵盖空协议附加、其他状态码、响应体、MIME/大小、多重 Content-Type 或整体兼容性。原版 44 项配置未声称逐字由 Rust 执行；Rust 的独立引擎回归客户端位于现有两个集成测试文件。
