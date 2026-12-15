# 当前规则成员计数

普通非链规则支持将 `&RULE:msg`、`&RULE:rev`、`&RULE:severity` 和 `&RULE:logdata` 用作计数目标。计数表示成员是否存在（零或一），而非文本长度：存在的字面量或动态展开的 `logdata` 计为一；缺失成员计为零。数值操作符使用通常的十进制计数路径。

支持范围仅限普通规则上的这些精确选择器，不表示支持链所有权或其他成员选择器。范围及证据见 `verification/gaps/COUNT-RULE-MEMBER-001.md` 和 `verification/gaps/COUNT-RULE-LOGDATA-001.md`。T-1171 差异记录包含原版 v3.0.17 公开 API 原始证据包及复现步骤。
