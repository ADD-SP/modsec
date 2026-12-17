# 普通命名查询参数与请求方法的候选项效果

对于同时包含标量 `REQUEST_METHOD` 和一个或多个命名 `ARGS_GET:<key>` 和/或 `ARGS_POST:<key>` 选择器的普通规则（非规则链、非 `multiMatch`），成功候选项按原生选择器顺序处理。每个命名参数的重复值保持原生反向遍历顺序。混合成功与缺失的键仍按候选顺序处理；缺失的选择器不产生候选项。普通 TX `setvar` 效果会针对每个成功候选项重放；规则仍只保留一条消息，其元数据来自排序后最后一个成功候选项。捕获值与对应候选项保持配对，后续阶段可读取最终 TX 状态。

此限定行为不改变规则链或 `multiMatch` 语义、标量 TX/ByMsg、NAMES、宿主覆盖、解析或请求头处理。公开的多 GET 键及 POST+method 示例、测量结果和明确限制见 `verification/gaps/ORDINARY-MIXED-QUERY-METHOD-EFFECTS-001.md` 及其所链接的留存证据。证据仅使用有限的合成水果标签 pass/log 规则，不代表普遍兼容性结论。
