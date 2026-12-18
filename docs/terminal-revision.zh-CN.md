# 文件末尾的修订号写法

原版 v3.0.17 扫描器会把动作列表的右双引号和物理换行符包含在文件末尾
最后一个**未加单引号**的 `rev:` 值中。Rust 加载器为 `SecRule` 和
`SecAction` 保留这些字节，包括末尾空白。

```apache
SecRule RULE:rev "@streq berry-r9" "id:293901,phase:1,pass,log,rev:berry-r9"
```

若以 LF 结束，该规则的候选值为 `berry-r9"\n`，因此不会匹配。
改用 `rev:'berry-r9'` 或 `rev:berry-r9,log`，候选值为 `berry-r9`，能够匹配。
修订号字节按字面保留，不会递归展开宏。这也影响规则标签和保留消息中的修订号元数据。

本修复仅覆盖物理文件末尾，不表示已完整实现原版的自由文本扫描行为。
跨声明吞入文本及其他元数据动作不在范围内。复现方式、已知限制、原版与 Rust
配对证据及保持开放的独立复验记录见
[`TERMINAL-REVISION-001`](../verification/gaps/TERMINAL-REVISION-001.md)。
