# T-2363: scalar ByMsg header occurrence order

This record narrows the FAST discrepancy publicly reported in ADD-SP/modsec PR #1111, comment #7805666379. It uses only synthetic fruit labels and a scalar `TX:kernel` rule. The exact public fenced configuration is `header-order-minimal.conf` (SHA-256 `0f24fb5cd635b5cc2a91c810ec433289a2073f0edb8f1e4d0064b26927192eaf`). The public comment specifies POST `/grove`, HTTP/1.1, empty bodies, and ordered headers `X-QUINCE: rambutan`, then `X-Quince: rambutan`.

The public report did not include historical raw configuration/input bytes. The cited fence was recovered verbatim from the public comment and hash-verified; its prose inputs are recorded above. No historical inode or byte provenance is claimed beyond that public fence. The BEFORE/AFTER paired run compiled source clients for public v3.0.17 and Rust, with shared physical input files. See the participating Designer's artifact `da69f134-b6a4-4d77-a7c0-a73bf951843c` (SHA-256 `df6bbc77eb2172743a294d60f803c3b60572e5f8df91ffcfb61a71e2b2f1ba1f`) for source, raw output, normalized records, commands, versions, and the finite variant set. At reproduction time the artifact was not available to this author for Git vendoring; the Driver was asked for archive access. The artifact's report says source was compiled independently, both clients consumed identical shared physical files, and no intervention API, traffic, credentials, real headers or instrumentation were used.

## Paired result (participating Designer; not independent verification)

At task base `19b83067a44942d5eef2a3ae6096c769fc1c2b11`, 8 configurations × 18 transactions produced 288 phase snapshots: 228 equal, 60 different. The exact public upper-first input yielded native phase-2 IDs `954002,954003`, versus Rust `954002,954004`; TX.path was native `start/REQUEST_HEADERS:X-Quince/REQUEST_HEADERS:X-QUINCE` and Rust `start/REQUEST_HEADERS:X-QUINCE/REQUEST_HEADERS:X-Quince`. Reversing header order reverses the observed order. The matched name retains each physical occurrence's case. Controls cover other synthetic fruit, bare/quoted operands, original-only, added-only, both, duplicate equal casing, three casing occurrences, missing/nonmatch, fresh transactions and exact message selection.

At production checkpoint `012d0555bdeef618d4fee5231ad2e57694a198af`, all 288/288 ordered public message snapshots matched native; 3344 separate finite assertions passed. All 60 previously observed differences were resolved. Native raw records were identical before/after, and restored physical-input hashes matched the BEFORE receipts; inode continuity was lost across workspaces and is not claimed. This measurement is on the first production checkpoint; following commit `8b78a8577f70be79bbdcd87dcc680a8171b47a14` only ran rustfmt, with focused target tests rerun. No claim of independent verification or blanket compatibility.

## Implementation and limits

For scalar `TxValue` message additions only, added `REQUEST_HEADERS:name` candidates now use the existing typed header projection and replay its selected physical occurrences in reverse projection order, preserving each actual header name as the matched name. The bridge algorithm, ordinary header selectors, other update families, and query duplicate behavior are untouched. Existing message identity, initial scalar candidate and per-match action replay remain intact. `#1108` query duplicate residual is explicitly separate and remains open. No §6.4 unsafe object was modified; the path indirectly reaches existing `variables::headers` / `collection_indices` / `header_bridge::ffi::header_indices`, which requires dedicated current-head Safety evidence before merge.

### Reproduction entry points

- Permanent Rust regression: `cargo test -p modsec --test target_update --locked scalar_message_header_additions_replay_native_projection_order_and_spelling`
- Full shared target: `cargo test -p modsec --test target_update --locked`
- Paired native/Rust source-built evidence and complete commands: Designer archive above, reproduction command `bash reproduce.sh /path/to/repo 19b83067a44942d5eef2a3ae6096c769fc1c2b11 before-repro` (extract archive first).

# 中文说明

本记录收窄记录 ADD-SP/modsec PR #1111 评论 #7805666379 公开报告的 FAST 差异。仅使用合成水果标签和标量 `TX:kernel` 规则。`header-order-minimal.conf` 是公开评论中的原始 fenced 配置，SHA-256 为 `0f24fb5cd635b5cc2a91c810ec433289a2073f0edb8f1e4d0064b26927192eaf`。公开评论指定 POST `/grove`、HTTP/1.1、空请求体，以及按顺序排列的请求头 `X-QUINCE: rambutan`、`X-Quince: rambutan`。

公开报告未提供历史原始配置/输入字节。本记录从公开评论逐字恢复 fenced 配置并核验哈希；其余输入按公开文字记录。不声称拥有历史 inode 或未公开字节。BEFORE/AFTER 对照使用分别从源码构建的官方 v3.0.17 与 Rust 客户端，并共享同一组物理输入文件。参与设计者的完整源码、原始输出、规范化记录、命令、版本和有限变体见 artifact `da69f134-b6a4-4d77-a7c0-a73bf951843c`（SHA-256 `df6bbc77eb2172743a294d60f803c3b60572e5f8df91ffcfb61a71e2b2f1ba1f`）。作者当前无法读取该 artifact 以纳入 Git，已向 Driver 请求访问。该报告称两端均使用相同物理文件，客户端由源码独立编译；未调用干预 API、未发送流量、未使用凭据/真实请求头，也未插桩。

## 配对结果（参与实现的 Designer 测量，非独立验证）

任务基线 `19b83067a44942d5eef2a3ae6096c769fc1c2b11` 上，8 种配置 × 18 个事务共 288 个阶段快照，其中 228 相同、60 不同。公开的先大写头输入中，原生 phase 2 规则 ID 为 `954002,954003`，Rust 为 `954002,954004`；原生 TX.path 为 `start/REQUEST_HEADERS:X-Quince/REQUEST_HEADERS:X-QUINCE`，Rust 为 `start/REQUEST_HEADERS:X-QUINCE/REQUEST_HEADERS:X-Quince`。反转头顺序后观测顺序也反转。匹配名称保留各物理头字段的大小写。控制覆盖其他合成水果、裸值/引号值、仅原始目标、仅新增目标、两者同时匹配、重复同大小写、三种大小写、缺失/不匹配、新事务及精确消息选择。

生产检查点 `012d0555bdeef618d4fee5231ad2e57694a198af` 上，288/288 个有序公开消息快照均与原生一致，另有 3344 项有限断言通过。此前观察到的 60 项差异均已消除。BEFORE/AFTER 原生原始记录一致，恢复后的物理输入哈希与 BEFORE 收据相同；工作区切换导致 inode 连续性丢失，因此不作此声明。这是首个生产检查点的测量；后续提交 `8b78a8577f70be79bbdcd87dcc680a8171b47a14` 仅执行 rustfmt，并重跑了定向测试。此结果不是独立验证，也不代表全面兼容。

## 实现与范围限制

仅对标量 `TxValue` 的 ByMsg 更新新增 `REQUEST_HEADERS:name` 候选：使用现有类型化头字段投影，并按投影顺序反向回放匹配的物理出现项，同时保留实际头字段名称作为匹配名称。未修改 bridge 算法、普通头字段选择器或其他更新类型；`#1108` 查询参数重复项差异完全独立且仍开放。原始标量目标、消息身份和逐匹配动作回放保持不变。未修改 §6.4 unsafe 对象，但该路径间接到达既有 `variables::headers`、`collection_indices`、`header_bridge::ffi::header_indices`，合并前仍需当前 head 的专门 Safety 证据。
