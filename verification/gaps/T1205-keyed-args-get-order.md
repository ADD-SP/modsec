# T-1205: keyed ARGS_GET candidate traversal

- Category: semantic difference; status: fixed locally, awaiting independent verification.
- Scope: ordinary literal `ARGS_GET:<member>` selector evaluation; no claim for regex selectors, form values, chains, or multi-match rules.
- Native evidence: `verification/evidence/T1179/` (configs, client, raw output, environment and reproduction). For `fruit=pear&fruit=plum`, native trace is `|plum|pear`; retained message/data use the last successful candidate `pear`. Swapping values yields `|pear|plum` and retained `plum`. Single/missing and fresh transaction controls are included. Bare `ARGS_GET` interleaving is grouped and explicitly not treated as arrival order.
- Rust reproduction: `crates/modsec/tests/t1205_keyed_args_get.rs` (added during follow-up; it currently exposes a Rust/native trace mismatch and is not passing) exercise trace, retained metadata, later TX read and host readback while preserving bare controls.
- Cause/fix: evaluator candidate collection was traversed in a different direction from native keyed query enumeration. Reverse only the selected, ordinary keyed query candidates before evaluation; project only the retained message/logdata value from the last success. Do not reverse host readback again or change global match state.
- Validation performed: `cargo test -p modsec --locked --test t1205_keyed_args_get` was run on the follow-up; it fails on the primary repeated-value trace (Rust `|pear|plum`, native `|plum|pear`). Prior claimed test path was absent from the saved checkpoint. Fix and rerun required before closure.
- Boundaries: no T1169 multi-action sequencing change; no claim for arbitrary collections, multiple assignments, or bare collection interleaving.

## 中文

- 类别：语义差异；状态：本地已修复，等待独立验证。
- 范围：普通字面量 `ARGS_GET:<member>` 选择器求值；不覆盖正则选择器、表单值、规则链或多匹配规则。
- 原生证据：`verification/evidence/T1179/`（配置、客户端、原始输出、环境及复现方式）。`fruit=pear&fruit=plum` 的原生 trace 为 `|plum|pear`，保留的消息/数据对应最后成功候选 `pear`；交换值则 trace 为 `|pear|plum` 且保留 `plum`。单值、缺失值和新事务控制均在其中。裸 `ARGS_GET` 交错顺序呈分组行为，不将其误认为到达顺序。
- Rust 复现：`crates/modsec/tests/t1205_keyed_args_get.rs`（后续新增；当前暴露 Rust/原生 trace 差异，测试尚未通过） 检查 trace、保留元数据、后续 TX 读取及宿主回读，并保留裸集合控制。
- 根因/修复：求值器候选集合遍历方向与原生带键查询枚举不同。仅在求值前反转普通带键查询候选；保留消息/日志数据仅投影最后成功值。不得再次反转宿主回读或改变全局匹配状态。
- 已执行验证：后续已运行 `cargo test -p modsec --locked --test t1205_keyed_args_get`，在主重复值 trace 断言失败（Rust `|pear|plum`，原生 `|plum|pear`）。此前声称的测试路径不在保存的检查点中。必须修复并复测后才能关闭。
- 边界：未改 T1169 多动作顺序；不声称覆盖任意集合、多重赋值或裸集合交错顺序。
