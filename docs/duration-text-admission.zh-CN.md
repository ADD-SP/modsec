# 保留规则文本中的 DURATION

`DURATION` 是标量变量：在 `msg` 或 `logdata` 中使用不带键的 `%{DURATION}`。加载规则时会拒绝 `%{DURATION.name}` 和 `%{DURATION:name}` 等带键形式，与本地测得的 ModSecurity v3.0.17 行为一致。不带键的标量引用、普通文本及其他有效动作仍受支持。运行时展开行为另见 [duration.md](duration.md)。

范围内的原生对照及可复现源码记录于 [T-1145](../verification/gaps/T-1145-duration-keyed-retained-text.md)。
