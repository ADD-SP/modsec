# 普通 allow 与可执行 block

规则可使用 allow、allow:request 或 allow:phase。这些是流程动作，
而非拒绝干预：它们跳过当前阶段后续规则。
不带参数的 allow 还跳过后续阶段，但不跳过日志阶段；request 范围跳过
请求阶段；phase 范围在下一阶段恢复。决定仅属于当前事务。
DetectionOnly 忽略 allow；Off 不求值规则。

示例：

    SecRuleEngine On
    SecRule REQUEST_METHOD "@streq GET" "id:71001,phase:1,allow:request,log,msg:'allowed'"
    SecRule REQUEST_METHOD "@streq GET" "id:71002,phase:3,deny,status:418"

默认 block 是标记，不是完整的干预默认值。
SecDefaultAction "phase:1,block,deny,status:400,log" 可以执行；
缺少真正干预动作的单独 block 默认值会被拒绝。规则必须显式使用 block
才执行该默认值。普通匹配规则没有干预动作时，不会隐式拒绝。
SecAction 支持普通 allow、deny、block 和 status。

无效的 allow 参数返回强类型 Syntax LoadError。
此范围不声明完整的 ModSecurity 兼容性：
默认 allow、动作更新、多个干预默认值、ctl On/Off、完整日志流，
以及未测量的阶段/请求体/规则链组合均为 HELD（待验证）。
输入、命令、实测结果与限制见 verification/gaps/evidence/T2785/REPORT.md；
关闭 Gap 需要独立复验。
