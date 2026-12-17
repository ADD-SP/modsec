# Anchored response-header name count projection

- **Category/status:** semantic discrepancy; implementation repaired in this increment, paired post-fix native replay and independent confirmation pending.
- **Scope:** `&RESPONSE_HEADERS_NAMES:/pattern/` collection-count projections only. Ordinary literal-name and total response-header counts are unchanged.
- **Public reproduction:** PR #923 discussion comments #7779953515 and #7780760202 report that native v3.0.17 returns 1 for one matching X-Basket occurrence and 2 for duplicates, while Rust returned 0. The 36-snapshot comparison recorded 20 differing count snapshots, affecting retained message logdata and TX values. Empty-valued matching headers count as present; missing/unattached and pre-attachment early-phase results are 0. Literal keyed and whole-collection controls agreed. This is distinct from the retained logdata mismatch in that report and from selector case-predicate observations.
- **Implementation:** `RuleCondition::RequestCount` now routes regex-keyed `RESPONSE_HEADERS_NAMES` counts through the existing compiled target-list selector and counts selected candidates. It does not change native ordering helpers or ordinary selector evaluation.
- **Regression:** `cargo test -p modsec --test request_count anchored_response_name_counts_project_matching_occurrences_only --locked` verifies empty, one, duplicate (including empty value), case and anchored-name controls, literal counts, total counts, logdata/TX consumers, phase attachment visibility and fresh-transaction isolation.
- **Linked identity:** Related name-count semantics are also catalogued in `T-1456-name-counts/`; that work concerns argument-name counts and is not claimed as the same root cause.
- **Evidence boundary:** The public historical observations are reproduced from full discussion text, not rerun here. Rust regression checks are local self-tests. No fresh paired Rust-vs-installed-v3.0.17 observation or post-fix raw ordered comparison is claimed in this record. Preserve the report's `counts.conf`/cases facts and run paired shared physical fixtures before independent closure.

## 中文

- **类别/状态：** 语义差异；本次已修复实现，修复后与原版配对复验及独立确认待完成。
- **范围：** 仅 `&RESPONSE_HEADERS_NAMES:/pattern/` 集合计数投影。普通字面名称计数和响应头总数保持不变。
- **公开复现：** PR #923 讨论 #7779953515、#7780760202 报告：有一个匹配的 X-Basket 时，原版 v3.0.17 返回 1，重复项时返回 2，而 Rust 返回 0。36 个快照中 20 个计数快照不同，并影响保留消息的 logdata 和 TX 值。空值但存在的匹配响应头计为存在；未附加/缺失及附加前的早期阶段为 0。字面键控和整个集合计数控制项一致。此差异独立于报告中的保留 logdata 差异，也不等同于选择器大小写谓词现象。
- **实现：** `RuleCondition::RequestCount` 现在通过已有编译目标列表选择器处理正则键控的 `RESPONSE_HEADERS_NAMES` 计数，并统计选中候选项；不修改原生排序辅助函数或普通选择器求值。
- **回归：** `cargo test -p modsec --test request_count anchored_response_name_counts_project_matching_occurrences_only --locked` 覆盖空集合、单项、重复项（含空值）、大小写及锚定名称控制、字面计数、总数、logdata/TX 消费路径、阶段附加可见性和新事务隔离。
- **关联身份：** `T-1456-name-counts/` 也记录了相关名称计数语义，但针对参数名称计数；不声称其与本问题根因相同。
- **证据边界：** 本文根据公开讨论全文复现历史观测，本轮未重新运行。Rust 回归是本地自测，不声称已完成修复后与已安装 v3.0.17 的配对观测或原始有序对比。独立关闭前须保留报告中的 `counts.conf`/cases事实并用相同物理夹具进行配对复验。
