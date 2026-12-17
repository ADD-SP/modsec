# 终止 tag 后缀字节保留

带引号的 `tag` 以普通开放后缀结束时，终止字面文本可跟在其后；SecRule 解析器仅在到达 EOF 时识别该最终后缀。LF 与 CRLF 源 framing 不会丢弃普通后缀字节。普通后缀中嵌入的 CR 会作为数据保留；LF 仍是物理记录分隔符。这并不允许吞并后续声明：实际后续规则仍是独立声明，在语法要求 EOF 的位置出现开放 tag 形式时仍会被拒绝。

共享 `rule_origin` 测试目标涵盖内存和文件解析、Include、字节保留、物理来源与诊断、规则顺序，以及闭合 tag/后续规则控制。准确范围和限制见 `verification/gaps/terminal-tag-literal-001.md`。官方对照只使用有限的合成果标签，不代表完整 ModSecurity 兼容性证明。
