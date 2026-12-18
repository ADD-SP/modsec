# FTW 有效请求映射

`host_request.py` 是针对已解码 FTW 输入的纯离线映射工具。默认值依据固定的 go-ftw 2.3.0 源码 `/opt/crs-reference/src/go-ftw-2.3.0/test/defaults.go`：方法 `GET`、URI `/`、版本 `HTTP/1.1`、协议 `http`、目标元数据 `localhost`、端口 `80`，以及空头部和空请求体。目标仅作为数据，不进行 DNS 解析或任何网络操作。

`method`、`uri`、`version`、`protocol`、`dest_addr` 和 `port` 的缺失或 YAML null 均使用固定 go-ftw 默认值。源 schema 的端口可空，固定版本的 `Input.GetPort()` 将 nil 映射为 80；显式端口 0 则保留为 0。`present` 仍记录显式出现且值为 null 的键，以区分其与缺失字段。非 null 的 `ordered_headers` 保留条目顺序和重复项，显式空列表也具有权威性。缺失或 null 对应 Go 的 nil 切片，会回退到 `headers`；固定的 go-ftw 2.3.0 在生成有序头部前会排序旧式映射的键。请求体优先使用 `data`，否则使用 `body`。文本按 UTF-8 编码，不改写内容。其他格式错误仍拒绝，包括非整数或越界的非 null 端口。运行 `python3 -m unittest discover -s verification/crs_offline -p test_host_request.py` 可验证默认值、顺序/存在性和错误路径。此测试仅覆盖映射器，不是原始阶段重放或 CRS 兼容性结果。

