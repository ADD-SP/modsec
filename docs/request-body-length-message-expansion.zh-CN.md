# 保留消息中的请求正文长度

对于已测量的阶段 2 普通 `text/plain` 请求，`msg` 和 `logdata` 中的 `%{REQUEST_BODY_LENGTH}` 文本展开在非空正文时输出十进制长度；正文为空时不输出字符。因此，`msg:'length=%{REQUEST_BODY_LENGTH}'` 在空正文时保留为 `length=`。

这与数值变量视图不同：空正文仍满足 `REQUEST_BODY_LENGTH @eq 0`。范围仅限阶段 2 和已测量的长度 0、4、5；不代表未提供正文、其他阶段、API、策略或正文媒体类型的行为。精确规则、实际输出、复现方法和限制见[配对差异记录](../verification/gaps/REQUEST-BODY-LENGTH-MSG-LOGDATA-001.md)。
