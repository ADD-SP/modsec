# Ordinary response-header candidate TX effects / 普通响应头候选 TX 效果

## English

Status: fixed in Rust; paired local public-client observation confirms the reported multiplicity on installed ModSecurity v3.0.17. This is a scoped §5.5 semantic-difference record, linked to public report [#782 comment 7757338958](https://github.com/ADD-SP/modsec/issues/782#issuecomment-7757338958). Root cause: ordinary unkeyed `RESPONSE_HEADERS` candidates were available, but standalone TX setvar effect dispatch omitted that collection and applied the write only to the retained singular match. The fix applies effects for each successful candidate. It does not sort or otherwise redefine cross-group action order.

Rules and paired synthetic inputs are in `rules.conf`, `native.cpp`, and `response_header_candidate_setvar.rs`. Both clients used the same physical `rules.conf`, pass/log-only rules, response status 200, and the same cases: duplicate mixed-case `X-Fruit` (two), three matches, reversed duplicate, one, miss, interleaved matching names, and a fresh transaction. The later TX readers log `TX two reader saw 2` or `TX three reader saw 3`.

Native: `g++ -std=c++17 verification/gaps/RESPONSE-CANDIDATE-TX-001/native.cpp -o /tmp/response-candidate-native $(pkg-config --cflags --libs modsecurity)`; run `/tmp/response-candidate-native verification/gaps/RESPONSE-CANDIDATE-TX-001/rules.conf`. `pkg-config --modversion modsecurity` reported `3.0.17`; runtime `whoAmI()` reported `ModSecurity v3.0.17 (Linux)`. Observation: two, reversed, fresh emitted reader 951002; three and interleaved emitted 951003; single and miss emitted no TX reader. Thus native count readers distinguish 2 and 3 as reported. `processResponseHeaders` returned 1 in these runs. No native source instrumentation or external traffic was used.

Rust: `cargo test -p modsec --test response_header_candidate_setvar --locked` passed (1 test); `cargo test --workspace --locked` passed. Regression assertions include count, subsequent TX reader values, and retained direct matched-name values for mixed-case/reversed candidates. Each `run` creates a fresh transaction. Exact Rust revision for this evidence: `84f2c85d0ba275649e3237ff7f325bf21aa7a6a5` (initial fix); the paired fixture and shared-config regression were tested at `0253ba5ce4a74689b3b18d948856b950d80aad11`; the evidence record was added in `a7138f98b9471f1c6bdef201f3bf27be1a2e46a2`.

Scope/limits: this covers ordinary positive direct unkeyed rules and simple TX effects, not keyed selectors or arbitrary ordering among groups. The limited interleaved case has three matching header values and sees count 3 on both observed paths; this is not a general cross-group ordering claim. Action-order and observer behavior beyond this case are not reassessed. No intervention policy or request behavior is changed. The original discrepancy is linked above; broader group-order differences remain unresolved and are deliberately not generalized here.

## 中文

状态：Rust 修复完成；本地公开客户端对照确认，已安装的 ModSecurity v3.0.17 呈现报告中的多重计数行为。本记录按 §5.5 记录限定范围的语义差异，关联公开报告 [#782 评论 7757338958](https://github.com/ADD-SP/modsec/issues/782#issuecomment-7757338958)。根因：普通无键 `RESPONSE_HEADERS` 候选值可用，但独立 TX `setvar` 效果分派遗漏该集合，只对保留的单个匹配执行写入。修复后对每个成功候选执行效果；不排序，也不重新定义跨组动作顺序。

规则和配对合成输入位于 `rules.conf`、`native.cpp` 和 `response_header_candidate_setvar.rs`。两端使用同一物理 `rules.conf`、仅 pass/log 规则、响应状态 200，以及相同用例：混合大小写重复 `X-Fruit`（两个）、三个匹配、重复项逆序、单项、未匹配、交错名称和新事务。后续 TX 读取规则会记录 `TX two reader saw 2` 或 `TX three reader saw 3`。

原生端命令：`g++ -std=c++17 verification/gaps/RESPONSE-CANDIDATE-TX-001/native.cpp -o /tmp/response-candidate-native $(pkg-config --cflags --libs modsecurity)`；运行 `/tmp/response-candidate-native verification/gaps/RESPONSE-CANDIDATE-TX-001/rules.conf`。`pkg-config --modversion modsecurity` 为 `3.0.17`；运行时 `whoAmI()` 为 `ModSecurity v3.0.17 (Linux)`。观测结果：两个、逆序和新事务触发读取规则 951002；三个及交错用例触发 951003；单项和未匹配未触发读取规则。因此原生后续读取可区分计数 2 和 3，复现报告。此运行中 `processResponseHeaders` 返回 1。未插桩原生源码，未发送外部流量。

Rust：`cargo test -p modsec --test response_header_candidate_setvar --locked` 通过（1 项）；`cargo test --workspace --locked` 通过。回归断言计数、后续 TX 读取结果，以及混合大小写/逆序候选的直接匹配名称保留值。每次 `run` 均创建新事务。本证据的 Rust 基线为 `0253ba5ce4a74689b3b18d948856b950d80aad11`（初始修复之后、加入配对配置和 TX 读取断言）；证据记录提交为 `a7138f98b9471f1c6bdef201f3bf27be1a2e46a2`。

范围与局限：仅涵盖普通、正向、直接、无键规则及简单 TX 效果，不涵盖键选择器或任意组间顺序。有限交错用例含三个匹配头值，两端观测均计数 3；这不构成一般跨组顺序结论。未重新评估该用例之外的动作顺序与观察器行为。未改变干预策略或请求行为。原始差异见上方链接；更广泛的组间顺序差异仍未解决，本变更不作泛化。
