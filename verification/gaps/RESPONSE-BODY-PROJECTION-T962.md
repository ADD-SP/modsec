# T-962: native response-body phase projection

Status: implemented and self-tested; independent review of the current revision pending. This record is permanent and self-contained. Native results below are from the participating designer, not an independent comparison or a Rust-vs-native equivalence claim.

## Scope and native method

Using the supplied `kon-modsec:swarm-v2` image and installed public ModSecurity v3.0.17 C++ API (`pkg-config --modversion modsecurity` returned `3.0.17`), the designer ran locally generated fruit-only transactions. No network, live traffic, security payloads, real logs, native source edits, or instrumentation were used. Rules observed public `tx.m_rulesMessages` (rule ID, message, data), phase return values, and intervention status. The primary configuration explicitly selected `text/plain`, with response-body access enabled and without `SecResponseBodyMimeTypesClear`. Input bytes were ordinary `apple`/`ap`/`ple`; a separate nonselected control used `image/png`.

Reproduction from the unpacked study directory:

```sh
./reproduce.sh
```

That script regenerates fixtures and runs:

```sh
g++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o client
./client limit32.conf cases.txt > limit32.raw 2>limit32.stderr
./client limit3.conf cases.txt > limit3.raw 2>limit3.stderr
./client limit32.conf fresh-cases.txt > fresh32.raw 2>fresh32.stderr
./client limit3.conf fresh-cases.txt > fresh3.raw 2>fresh3.stderr
python3 summarize.py > summary.txt
```

All 40 primary transactions (20 per limit, same ruleset per process) and 4 fresh-process transactions completed all stages with return value `1`; every intervention was inactive/status 200. Native observations:

| Condition | Phase 3 body / length strings | Phase 4 body / length strings | Phase 5 body / length strings |
|---|---|---|---|
| text/plain, no body append | empty / empty | empty / `0` | empty / `0` |
| text/plain, explicit zero-byte append | empty / empty | empty / `0` | empty / `0` |
| text/plain, `apple`, limit 32 | empty / empty | `apple` / `5` | `apple` / `5` |
| text/plain, `apple`, limit 3 ProcessPartial | empty / empty | `app` / `3` | `app` / `3` |
| nonselected image/png, any append shape | empty / empty | skipped | empty / empty |

Phase 3 is empty even when a response Content-Length header of `9` is supplied; that header does not alter later projection. Both variable collections count as one even when values are empty; exact `@rx ^$` rules distinguish empty strings from `0` (numeric `@eq 0` also matches empty and is not suitable evidence). Full and split (`ap`, `ple`) append produce the same result. The caller buffer was changed from `apple` to `pears` after phase 4 and before logging: phase 5 still saw `apple`, or `app` with limit 3. Subsequent/fresh absent and empty transactions did not inherit prior body values.

The designer also retained raw native output and exact source/environment details in its working study. To keep this repository record independently understandable, measured outcomes and commands are stated here rather than requiring artifact access.

## Rust regression and outcome

The permanent Rust regression is `crates/modsec/tests/response_body_limit.rs`, especially `partial_inspects_only_limited_prefix_and_transactions_are_independent`, `reject_boundary_and_media_gating`, and `rejected_response_body_is_not_exposed_to_logging_phase`. On an oversized Reject result, phase 4 now stores a borrowed empty snapshot before returning `Outcome::ResponseBodyRejected { status: 403 }`; phase 5 cannot fall back to the full original caller bytes. The regression uses only the ordinary `apple` label in an ordinary phase-5 rule message and confirms no match after rejection. No body bytes are copied or changed.

## Limits and caveats

This native study does not cover access-off, unspecified MIME, arbitrary binary, request bodies/JSON, repeated processing of one phase, or all MIME-clear/include orderings. An initial config with `SecResponseBodyMimeTypesClear` before the MIME directive skipped phase 4 and is not used as the selected-MIME control. The native matrix did not establish Reject behavior; Reject's phase-5 behavior is an adjacent Rust fix motivated by the review finding and is covered by the Rust regression, not claimed as native-measured. Native public rule data and exact-match rules were used, not a native direct body getter. No dependencies changed.

## 中文记录

状态：已实现并自测；当前修订的独立审查待进行。本记录为永久且自包含记录。下述原生结果来自参与设计者的测量，不是独立对照，也不声称已经证明 Rust 与原生实现完全等价。

## 范围与原生方法

设计者在提供的 `kon-modsec:swarm-v2` 镜像中，使用已安装的 ModSecurity v3.0.17 公共 C++ API（`pkg-config --modversion modsecurity` 返回 `3.0.17`），运行本地生成的水果标签事务。未使用网络、真实流量、安全载荷、真实日志；未修改或插桩原生源码。规则只观察公开的 `tx.m_rulesMessages`（规则 ID、消息、数据）、阶段返回值及干预状态。主配置显式选择 `text/plain` 并启用响应体访问，不包含 `SecResponseBodyMimeTypesClear`。输入仅为普通 `apple`、`ap`、`ple`；另以未选中的 `image/png` 作对照。

在解包后的研究目录中复现：

```sh
./reproduce.sh
```

脚本先生成夹具，然后运行上面英文记录列出的 `g++ ...` 构建、`limit32.conf`/`limit3.conf` 主测试、`fresh-cases.txt` 新进程测试及汇总命令。40 个主事务（每个限制值 20 个，共用进程内规则集）和 4 个新进程事务均完整完成各阶段，返回值为 `1`；干预均为 inactive/status 200。原生测量结果见上表：第三阶段响应体与长度均为空字符串；选中 MIME 的第四、第五阶段保留相同有效体和长度；空体在处理后的长度投影为 `0`；上限 3 的 ProcessPartial 将 `apple` 投影为 `app`/`3`；非选中 MIME 跳过第四阶段，阶段五二者仍为空字符串。省略 Content-Length 与提供值 `9` 不影响投影。变量计数为 1，故用精确 `@rx ^$` 区分空字符串与 `0`；数值 `@eq 0` 也会匹配空字符串。完整追加与分段追加结果一致。第四阶段后将调用方缓冲区从 `apple` 改为 `pears`，阶段五仍看到 `apple` 或 `app`。后续/新建缺失或空体事务没有继承先前的体。

## Rust 回归及结果

永久 Rust 回归位于 `crates/modsec/tests/response_body_limit.rs`，包括 `partial_inspects_only_limited_prefix_and_transactions_are_independent`、`reject_boundary_and_media_gating` 和 `rejected_response_body_is_not_exposed_to_logging_phase`。超限 Reject 时，阶段四在返回 `Outcome::ResponseBodyRejected { status: 403 }` 前写入借用的空快照，阶段五不会回退暴露调用方完整原始字节。回归使用普通 `apple` 标签、普通阶段五规则消息，确认拒绝后不匹配。不复制或修改响应体字节。

## 局限与注意事项

原生测量未覆盖 access-off、未指定 MIME、任意二进制、请求体/JSON、同一阶段重复处理或所有 MIME-clear/include 顺序。曾有 `SecResponseBodyMimeTypesClear` 位于 MIME 指令之前的初始配置跳过阶段四；它不是选中 MIME 的对照夹具。原生矩阵未测 Reject 行为；Reject 阶段五行为属于审查意见引出的相邻 Rust 修复，仅由 Rust 回归覆盖，不宣称已由原生实测。原生使用公开规则数据及精确匹配规则观察，而非直接 body getter。未变更依赖。
