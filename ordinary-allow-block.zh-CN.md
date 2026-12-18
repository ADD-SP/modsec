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

## 为证据示例提供请求输入

`action_flow_probe` 读取本地规则文件，不读取原生事务帧。为兼容既有用法，
默认输入仍为 `GET /path1?key=value`；规则中出现 POST 不会将请求变为 POST。
每次运行现在都会打印实际使用的方法及 URI。对照时请显式提供两者，例如：

```sh
cargo run -p modsec --example action_flow_probe --locked -- \
  --method POST --uri /ordinary verification/gaps/evidence/T2821/original/hit.conf
```

匹配请求会以状态码 418 拒绝；`--method GET` 会继续并产生 `after` 消息。
公开 #1339 报告误将不同请求输入进行比较；原始证据、当前配对结果及局限见
`verification/gaps/evidence/T2821/REPORT.md`。这不代表全面兼容性结论。
