# FULL_REQUEST 与 FULL_REQUEST_LENGTH

引擎在规则目标和宏展开中支持这两个标量请求变量。请求体在 phase 2 发布前，两者均解析为空值。`FULL_REQUEST` 按字节处理并保留请求头插入顺序。每个请求头格式为 `名称: 值\n`，随后追加两个 LF 字节及借用的请求体字节。`FULL_REQUEST_LENGTH` 是该聚合值的十进制字节数，而非字符数。

例如，请求头依次为 `apple: pear`、`Content-Type: text/plain`，请求体为 `fig` 时，聚合字节为：

```text
apple: pear\nContent-Type: text/plain\n\n\nfig
```

长度为 42 字节。可执行回归测试为 `cargo test -p modsec --test request_body_contracts full_request --locked`。
