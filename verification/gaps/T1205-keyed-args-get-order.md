# T-1205: keyed ARGS_GET candidate traversal

- Category: semantic difference; status: fixed locally, awaiting independent verification.
- Scope: ordinary literal `ARGS_GET:<member>` selector evaluation; no claim for regex selectors, form values, chains, or multi-match rules.
- Native evidence: `verification/evidence/T1179/` (configs, client, raw output, environment and reproduction). For `fruit=pear&fruit=plum`, native trace is `|plum|pear`; retained message/data use the last successful candidate `pear`. Swapping values yields `|pear|plum` and retained `plum`. Single/missing and fresh transaction controls are included. Bare `ARGS_GET` interleaving is grouped and explicitly not treated as arrival order.
- Rust regression: `crates/modsec/tests/t1205_keyed_args_get.rs::keyed_repeated_query_traversal_trace_metadata_and_controls` exercises the keyed traversal trace, retained message/logdata metadata, keyed and bare host readback, swapped and interleaved values, singleton/missing inputs, and a fresh transaction. The test keeps traversal trace assertions separate from stored-order/readback assertions.
- Cause/fix: evaluator candidate collection was traversed in a different direction from native keyed query enumeration. Reverse only the selected, ordinary keyed query candidates before evaluation; project only the retained message/logdata value from the last success. Do not reverse host readback again or change global match state.
- Validation history: earlier follow-up execution of `cargo test -p modsec --locked --test t1205_keyed_args_get` failed on the repeated-value trace (`|pear|plum` versus native `|plum|pear`); that failure is retained here as discovery evidence, not described as the current result. At checkpoint `019ed879775ae3ead456711c8d6b72cfc9966d7f`, the same command passed (1 test, 0 failed). The test source and native fixtures are present in that checkpoint. This is implementer self-test, not independent verification.
- Boundaries: no T1169 multi-action sequencing change; no claim for arbitrary collections, multiple assignments, or bare collection interleaving.

## 中文

- 类别：语义差异；状态：本地已修复，等待独立验证。
- 范围：普通字面量 `ARGS_GET:<member>` 选择器求值；不覆盖正则选择器、表单值、规则链或多匹配规则。
- 原生证据：`verification/evidence/T1179/`（配置、客户端、原始输出、环境及复现方式）。`fruit=pear&fruit=plum` 的原生 trace 为 `|plum|pear`，保留的消息/数据对应最后成功候选 `pear`；交换值则 trace 为 `|pear|plum` 且保留 `plum`。单值、缺失值和新事务控制均在其中。裸 `ARGS_GET` 交错顺序呈分组行为，不将其误认为到达顺序。
- Rust 回归测试：`crates/modsec/tests/t1205_keyed_args_get.rs::keyed_repeated_query_traversal_trace_metadata_and_controls` 检查带键遍历 trace、保留的 message/logdata 元数据、带键及裸集合宿主回读、交换及交错值、单值/缺失输入和新事务。遍历 trace 断言与存储顺序/回读断言分别验证。
- 根因/修复：求值器候选集合遍历方向与原生带键查询枚举不同。仅在求值前反转普通带键查询候选；保留消息/日志数据仅投影最后成功值。不得再次反转宿主回读或改变全局匹配状态。
- 验证记录：较早的后续执行 `cargo test -p modsec --locked --test t1205_keyed_args_get` 在重复值 trace 断言失败（`|pear|plum` 与原生 `|plum|pear`）；此失败作为发现证据保留，不代表当前结果。在检查点 `019ed879775ae3ead456711c8d6b72cfc9966d7f`，相同命令通过（1 项测试，0 项失败）。该检查点中测试源码及原生夹具均存在。此为实现者自测，不是独立验证。
- 边界：未改 T1169 多动作顺序；不声称覆盖任意集合、多重赋值或裸集合交错顺序。
