# VERIFY-CHECKSUM-001

- 类别：功能缺失；状态：部分实现，待独立确认。
- 基线：`d5299ef1dba7061db57e39222aa986e0bbfc9c1e`；任务 T-2763，与 T-2761 协调。
- 根因：编译器尚未加载或执行校验操作符。
- 已实现：verifyCC 固定正则、完整输入重叠字节搜索、Luhn、TX.0 捕获、否定及转换后输入。
- 剩余：verifySSN、verifyCPF、verifySVNR 继续明确拒绝。观察到原版接受加载；原版执行为 held（待执行）。其不同搜索语义尚未实现。
- 证据、确切普通输入、公开客户端：`verification/T2763/`。
- 复现及限制见该目录 README；永久单元回归见 `regex::tests::verify_cc_*`，事务及加载回归见 `tests/phase1/verify_cc.rs`。
- 不宣称全家族兼容或独立确认；完整日志/阶段一致性和 PCRE1 配置均为 held。
