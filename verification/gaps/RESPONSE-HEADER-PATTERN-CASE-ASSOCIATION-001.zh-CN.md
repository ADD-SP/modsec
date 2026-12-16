# RESPONSE-HEADER-PATTERN-CASE-ASSOCIATION-001

- **类别/状态：** 未解决的选择器/候选语义差异；不属于 T-1923 的 logdata 修复范围。
- **公开观测：** 合并后证据评论 #7779953515 报告五个标签快照还出现大小写变体谓词差异。重构的精确规则为：

```apache
SecRule RESPONSE_HEADERS:/^X-Basket$/ "@streq kumquat" "id:894104,phase:1,pass,log,msg:'p1kumquat',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p1kumquat',setvar:TX.p1kumquat=%{MATCHED_VAR},setvar:TX.p1kumquatn=%{MATCHED_VAR_NAME}"
```

输入顺序为 `x-basket=kumquat;X-Basket=nectarine`。原生保留规则 894104 及其效果；Rust 不保留该规则。phase 2、phase 3 对应规则为 894204/894304。重构矩阵共有五个累计差异：`case-variant-pre` phase 1/2/3 与 `case-variant-between` phase 2/3。未声称已查明根因。

## 证据及范围

基线/候选原始配对结果和读取相同文件的复现程序位于 `verification/gaps/evidence/T1923/paired.tar.gz`（SHA-256 `07aaa7821e426e02f7325ee56f3af8334d97679112aa48a306e6cfbfca1dcfb8`）。完整原始夹具不可用；此规则/输入明确作为重构观测保存。原生观测及 Rust 差异在 T-1923 修复前后均未变化。该范围修复解决的是单独的 retained-logdata 关联问题；没有更改此选择器谓词。

此问题必须与命名响应头 count 记录以及 `RESPONSE-HEADER-REGEX-LOGDATA-001` 分开。问题尚未解决，也不代表一般的大小写不敏感匹配结论。
