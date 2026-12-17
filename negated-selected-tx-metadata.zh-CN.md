# 否定式模式选择 TX 谓词

对于普通模式选择 TX 字符串比较 `!@streq`，否定条件按每个实际选中的候选项分别求值。只要至少一个候选值不同于操作数，规则即成功；空候选集仍为失败。成功规则以满足否定条件的候选项作为消息上下文，候选相关动作/宏也使用这些非等值候选项，而不是与正向操作数相等的候选项。

当前引擎保持既有候选迭代/存储顺序；本改动不重新定义顺序，也不扩展其他选择器系列。普通标签成对夹具显示，反转插入顺序仍存在独立的保留上下文差异，正向多匹配元数据也有单独 Gap。实测范围、原始证据和局限见 `verification/gaps/TX-SELECTED-MIXED-CANDIDATE-EVENTS-001.md` 与 `verification/gaps/TX-SELECTED-NEGATED-MATCH-METADATA-001.md`。

永久测试位于 `crates/modsec/tests/labels/tx_regex_numeric.rs`，并归入现有 `label_semantics` 集成测试二进制；覆盖请求头和请求体两个阶段。
