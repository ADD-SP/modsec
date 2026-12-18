# FTW 有效请求映射

`host_request.py` 是针对已解码 FTW 输入的纯离线映射工具。默认值依据固定的 go-ftw 2.3.0 源码 `/opt/crs-reference/src/go-ftw-2.3.0/test/defaults.go`：方法 `GET`、URI `/`、版本 `HTTP/1.1`、协议 `http`、目标元数据 `localhost`、端口 `80`，以及空头部和空请求体。目标仅作为数据，不进行 DNS 解析或任何网络操作。

非 null 的 `ordered_headers` 保留条目顺序和重复项，显式空列表也具有权威性。缺失或 null 对应 Go 的 nil 切片，会回退到 `headers`；固定的 go-ftw 2.3.0 在生成有序头部前会排序旧式映射的键。`present` 仍单独记录原始输入显式提供的键。请求体优先使用 `data`，否则使用 `body`。文本按 UTF-8 编码，不改写内容。错误类型或格式不隐式规范化，而是拒绝。运行 `python3 -m unittest discover -s verification/crs_offline -p test_host_request.py` 可验证默认值、顺序/存在性和错误路径。此测试仅覆盖映射器，不是原始阶段重放或 CRS 兼容性结果。

方法、URI、版本、协议和目标地址字段缺失或 YAML 值为 null 时均使用上述默认值。`present` 仍记录值为 null 的键，以区别于未提供字段；其他非文本错误值仍会拒绝。
