# Engine stage expectation records

The offline Engine bridge reports `prepared_stages` for every decoded stage, not only the first. Each record retains source, rule/test identity, index, input and the original decoded `output` predicate (including nested and empty mappings). `expectation_present` distinguishes an absent output channel from an observed empty output mapping. `predicate_states` classifies recognized predicates as `supported`, unrecognized predicates as `unknown`, malformed recognized predicates as `invalid`; these are support assessments, not verdicts. `assertion_status` remains `not_evaluated` whenever an output channel exists. No prediction is treated as passing merely because the engine ran.

Rust stage output describes observations made by the bridge. An unavailable observation must remain unavailable; it must not be encoded as an observed empty value. Invocation ordering and expectation evaluation in the existing adapter are unchanged.

# 引擎阶段期望记录

离线 Engine 桥接器会为每个已解码阶段（而不只是首阶段）输出 `prepared_stages`。每条记录保留来源、规则/测试标识、索引、输入以及原始解码的 `output` 谓词（包括嵌套映射和空映射）。`expectation_present` 用于区分缺失 output 通道与已观察到的空 output 映射。`predicate_states` 将已识别谓词标为 `supported`、未知谓词标为 `unknown`、格式错误的已识别谓词标为 `invalid`；这些是支持度判断，不是实际判定结果。只要存在 output 通道，`assertion_status` 就保持为 `not_evaluated`。引擎成功运行不会令任何预测自动通过。

Rust 阶段输出仅描述桥接器实际观察到的内容。不可用的观察必须保持不可用，不能编码成已观察到的空值。现有适配器的调用顺序和期望语义保持不变。
