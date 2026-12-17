# 普通命名查询参数与请求方法的候选项效果

对于同时包含标量 `REQUEST_METHOD` 和命名 `ARGS_GET:<key>` 或 `ARGS_POST:<key>` 选择器的普通规则（非规则链、非 `multiMatch`），成功候选项按原生选择器顺序处理。每个命名参数的重复值保持原生反向遍历顺序。普通 TX `setvar` 效果会针对每个成功候选项重放；规则仍只保留一条消息，其元数据来自排序后最后一个成功候选项。捕获值与对应候选项保持配对，后续阶段可读取最终 TX 状态。

此限定行为不改变规则链或 `multiMatch` 语义、标量 TX/ByMsg、NAMES、宿主覆盖、解析或请求头处理。测量证据及明确限制见 `verification/gaps/ORDINARY-MIXED-QUERY-METHOD-EFFECTS-001.md`。证据仅使用有限的合成水果标签 pass/log 规则，不代表普遍兼容性结论。
