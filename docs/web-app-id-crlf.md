# `SecWebAppId` and CRLF

For an ordinary bare ASCII label separated by exactly one ASCII space, the effective value preserves the physical CR byte on a CRLF line. Thus `SecWebAppId Plum` terminated by LF configures `Plum`; the same directive terminated by CRLF configures `Plum\r`. This is a compatibility observation, not a recommendation to rely on line-ending bytes. It is distinct from bytes before the line ending. See the [compatibility evidence](../verification/gaps/T-1610-webappid-crlf.md).

# `SecWebAppId` 与 CRLF

对于恰好由一个 ASCII 空格分隔的普通 ASCII 裸标签，CRLF 行结束符中的 CR 字节会保留在有效值中。因此以 LF 结束的 `SecWebAppId Plum` 配置为 `Plum`，而以 CRLF 结束的相同指令配置为 `Plum\r`。这是兼容性观察结果，并非建议依赖行结束符字节。该 CR 与行结束符前的内容不同。参见[兼容性证据](../verification/gaps/T-1610-webappid-crlf.md)。
