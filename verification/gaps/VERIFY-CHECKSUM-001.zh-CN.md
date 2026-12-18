# VERIFY-CHECKSUM-001

- 类别：功能缺失；状态：部分实现，待独立确认。
- 基线：`d5299ef1dba7061db57e39222aa986e0bbfc9c1e`；任务 T-2763，与 T-2761 协调。
- 根因：编译器尚未加载或执行校验操作符。
- 已实现：verifyCC 固定正则、完整输入重叠字节搜索、Luhn、TX.0 捕获、否定及转换后输入。
- 剩余：verifySSN、verifyCPF、verifySVNR 继续明确拒绝。观察到原版接受加载；原版执行为 held（待执行）。其不同搜索语义尚未实现。
- 证据、确切普通输入、公开客户端：`verification/T2763/`。
- 复现及限制见该目录 README；永久单元回归见 `regex::tests::verify_cc_*`，事务及加载回归见 `tests/phase1/verify_cc.rs`。
- 不宣称全家族兼容或独立确认；完整日志/阶段一致性和 PCRE1 配置均为 held。

## T-2786 增量（仍未关闭）

实现提交 `20612c0374249a0f5a9be4da88c1a12fc9ada5a8`，发现基线
`da3a5173b552570f4a17e6f3c827643c5d0917cb`。补齐有效正则的 SSN/CPF/SVNR
加载及执行、后缀搜索及完整匹配/组逆序、TX.0 捕获、否定和转换。根因是缺少编译准入
及独立候选/校验策略。保留原版 SVNR 全八/全九的接受行为。
证据、命令及限制见 `verification/T2786/`，永久回归在共享 phase1/verify_cc 模块及
regex::tests::remaining_verification_checksums_and_byte_boundaries。
原版接受错误正则 `(` 而 Rust 拒绝，继续 OPEN；原版错误正则执行、非前进捕获模式、
PCRE1、资源错误/日志对齐及独立确认均 HELD。本次仅部分实现，不关闭此项。
