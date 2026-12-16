# EARLY-RESPONSE-HEADERS-001 — early attached response-header collections

Status: author evidence recorded; independent review and §6.4 evidence remain required. This is a scoped observation, not a broad compatibility claim or Gap closure.

## Scope and evidence

The earlier reported residual (#889, evidence 7767758647) was that ordinary attached `X-Note` plus `Content-Type` produced native count two but Rust count zero in phases 1/2. The #901 fix makes response-header collections visible when attached: values, names, total and named counts. Headers attached after phase 1 are not retroactive and are visible in phase 2; phase 3 behavior is unchanged. Empty attached values remain distinguishable from absent headers. Regressions: `crates/modsec/tests/early_response_headers.rs`.

Participating designer agent-4225's native v3.0.17 source dossier is preserved in `T-1767-native/` (artifact `b12310cb-aade-481d-abf6-0e144b155fa8`, SHA-256 `8b10bece34921b66c312a4b9f3f8f939fe957a0942340303277415c34be3722d`). It contains exact rule inputs, native source excerpts/license, allowlisted build/version data, raw transcripts, normalized transcripts and assertions. Observation timestamp: 2026-12-16T11:37:22Z; native version: ModSecurity 3.0.17; compiler g++ 14.2.0; reference-image reproduction command: `sh reproduce.sh`; as of the current dossier, source, generator, validators, and exact compiler command are checked in (see `T-1767-native/README.md`). The source reports 27 phase snapshots: pre-attached `X-Fruit: apple`, `Content-Type: text/plain`, `X-Fruit: pear` yields total/named counts 3/2 at p1,p2,p3; attachment between p1/p2 yields 0/0,3/2,3/2; late attachment yields 0/0,0/0,3/2. Missing/fresh is 0/0; attached empty is 1/1 with empty value. Within-key duplicate order is apple,pear; the global order is grouped by header key, not interleaved insertion order. Callback and retained messages agree; TX copies/readback retain observed counts. See native raw and normalized files for every record.

The Rust permanent tests use their own ordinary synthetic `X-Note: green` and `Content-Type: text/plain` fixtures (not the identical native input). They assert preattached phase-1 visibility, post-phase-1 attachment phase-2 visibility without retroactivity, names/values/counts, duplicates, empty/missing, and fresh transactions. `attachment_lifecycle_keeps_phase_three_fresh_and_failed_ordering_stable` additionally observes TX assignment `saved=green` at phase 1 and again after phase 3, retained rule message, and response-header readback. This demonstrates the evaluated TX value persists across later evaluation; it does not mutate borrowed host bytes or claim mutation-after-copy semantics. The native evidence independently demonstrates timing/count cases and native TX copy/readback with its stated `X-Fruit` fixtures; no claim is made for untested shared details. Existing response scalar, status, protocol, body, tags and ById scope are not changed by this increment.

## Reproduction / results

Rust command: `cargo test -p modsec --test early_response_headers --locked`; expected and observed: all scoped regression tests pass. Native reproduction and assertions are recorded in `T-1767-native/README.md`, `assertions.txt`, `counts-copy.assertions.txt`, `raw.txt`, `counts-copy.raw.txt`, and normalized JSON. The original reported behavior was native 2 versus Rust 0 for preattached headers at phases 1/2; after the fix Rust exposes the attached collection. No live traffic, intervention, instrumentation, or security test was used. No invalid-order result, arbitrary byte/header ordering, concurrency, phase4+, or unrelated response behavior is claimed. Native dossier is participating-author evidence, not independent verification or §6.4 Safety evidence.

## §6.4 candidate object inventory

No project-authored `unsafe`, FFI, or unsafe impl is introduced. Candidate indirectly affected safe paths for independent exact-head inventory: response collection selectors and `collection_indices`/`header_indices`; response `headers`/`header_names`; retained plural metadata matching (`evaluate::plural_metadata_match`); `modsec_header_indices` extern declaration and call; native `header_index_order.cpp` helper and C++ build path. These are indirectly reachable because the newly available attached response header values/names can now flow through the early-phase selector paths. Detector extern/C shim paths are not reached by these selector reads and are not identified as affected. No unsafe impl or unsafe function implementation was added or changed. This identifies candidate objects only: independent §6.4 per-object reports remain required on the final exact head; this author record is not Safety clearance.

## 中文

状态：已记录作者证据；仍需独立审查和 §6.4 证据。本记录仅描述有限范围，不构成广泛兼容性声明或 Gap 关闭。

早先 #889（证据 7767758647）报告：普通 `X-Note` 与 `Content-Type` 已附加时，原版 phase 1/2 的总数为 2，而 Rust 为 0。#901 修复后，响应头在附加后可被读取，包括值、名称、总数和按名计数。phase 1 后才附加的头不会追溯影响 phase 1，在 phase 2 可见；phase 3 行为保持不变。已附加空值与缺失头可区分。永久回归位于 `crates/modsec/tests/early_response_headers.rs`。

参与设计者 agent-4225 的原版 v3.0.17 源码证据保存在 `T-1767-native/`（artifact `b12310cb-aade-481d-abf6-0e144b155fa8`，SHA-256 `8b10bece34921b66c312a4b9f3f8f939fe957a0942340303277415c34be3722d`）。其中包括精确规则输入、原版源码摘录与许可证、允许记录的版本/构建数据、原始及规范化输出和断言。观察时间 2026-12-16T11:37:22Z；ModSecurity 3.0.17，g++ 14.2.0；参考镜像命令 `sh reproduce.sh`（本仓库未包含可执行程序/脚本）。27 个阶段快照表明：预先附加 `X-Fruit: apple`、`Content-Type: text/plain`、`X-Fruit: pear`，p1/p2/p3 总数/按名数均为 3/2；在 p1 与 p2 间附加则为 0/0、3/2、3/2；较晚附加为 0/0、0/0、3/2。缺失/新事务为 0/0；空值已附加时为 1/1 且值为空。相同名称内重复值顺序为 apple、pear；不同名称不是全局插入顺序，而按名称分组。回调与保留消息一致；TX 副本/读回保留观测计数。逐项原始与规范化数据见原版记录。

Rust 永久回归使用自身普通合成夹具 `X-Note: green` 和 `Content-Type: text/plain`，并非与原版完全相同的输入。测试断言预附加的 phase1 可见性、phase1 后附加于 phase2 可见且不追溯、名称/值/计数、重复、空/缺失及新事务。`attachment_lifecycle_keeps_phase_three_fresh_and_failed_ordering_stable` 还观察 phase1 的 TX 赋值 `saved=green` 在 phase3 后仍存在、保留的规则消息及响应头读回。这证明求值后的 TX 值在后续阶段仍可读取；测试没有修改借用的宿主字节，也不声称验证了修改后复制语义。原版证据以 `X-Fruit` 夹具独立证明时序/计数及原版 TX 副本/读回；不外推未测试的共享细节。此次未改变响应标量、状态、协议、正文、标签或 ById 范围。

Rust 命令：`cargo test -p modsec --test early_response_headers --locked`；预期及观测：本范围回归通过。原版命令和断言见 `T-1767-native/README.md`、断言文件、原始输出及规范化 JSON。原始报告的差异为预附加响应头在 phase1/2 原版计数 2、Rust 计数 0；修复后 Rust 可见已附加集合。未使用真实流量、干预、插桩或安全测试。未声明非法顺序、任意字节/全局排序、并发、phase4+ 或其他响应行为。原版材料是参与设计者的作者证据，不是独立验证或 §6.4 安全证据。

## §6.4 候选对象清单

本次未新增项目自有 `unsafe`、FFI 或 unsafe impl。独立人员须在精确 head 上逐项报告：响应集合 selector、`collection_indices`/`header_indices`、响应 `headers`/`header_names`、保留 plural 元数据匹配 `evaluate::plural_metadata_match`、`modsec_header_indices` extern 声明及调用、原生 `header_index_order.cpp` helper 和 C++ 构建路径。新增早期可见集合可经这些路径进入选择器；detector extern/C shim 不由这些 selector 读取到达，未列为受影响对象。本次未新增或修改 unsafe impl/unsafe fn 实现。此处仅列候选对象，仍须针对最终精确 head 完成独立 §6.4 逐对象报告，作者记录不构成 Safety 放行。
