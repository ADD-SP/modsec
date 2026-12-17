# 整个事务集合目标

普通 `SecRule TX` 选择当前已赋值的各个事务局部值，而非字符串“TX”。
操作符与转换逐值执行；成功候选通过匹配变量上下文公开 `TX:key`。
缺失或空集合没有候选，否定操作符也不例外。
动作赋值可由后续规则及公开 `tx_get` / `readback(b"TX")` 读取。
不同事务保持独立。

例如：

```apache
SecRuleEngine On
SecAction "id:248030,phase:1,pass,nolog,setvar:TX.apple=pear,setvar:TX.plum=guava"
SecRule TX "@streq pear" "id:248031,phase:1,pass,log,msg:'pear label',setvar:TX.later=melon"
SecRule TX:later "@streq melon" "id:248032,phase:1,pass,log,msg:'later label'"
```

本增量覆盖单独的整个 TX 值目标。既有的按键、正则选择 TX 及宿主整个
TX 回读保持不变。不实现整个 TX 的目标联合、排除、计数、隐式阶段准入或
省略动作语法。本次未穷尽对照多个值同时匹配、捕获顺序及所有操作符。
没有新增公开 Rust API、依赖或 unsafe 代码。证据与命令见
[`verification/whole-tx`](../verification/whole-tx/README.md)。

独立的 whole-TX 规则有多个匹配值时，保留的 `logdata` 使用最后一个成功候选的
上下文。动作仍依次处理成功值；后续按键读取 TX 可观察动作效果。参见 T2492-001
及 `verification/whole-tx-logdata` 中普通的不同值、重复值和空值水果用例。
