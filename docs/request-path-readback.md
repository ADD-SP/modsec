# Request line and path host readback

`Transaction::readback` now accepts the exact unkeyed selectors `REQUEST_LINE`, `REQUEST_FILENAME`, and `REQUEST_BASENAME`. It delegates to the existing request-variable projection, preserving explicit-line bytes, synthesized line presence only when protocol is supplied, and decoded path/basename semantics (query excluded). A missing basename remains `None`; an explicitly supplied line is borrowed, while projections that synthesize or decode bytes are owned. Keyed forms remain unsupported. This is a host readback API, not a native API parity claim. Baseline at implementation: these three projections existed for rule evaluation but were rejected by transaction readback. Tests use local synthetic fruit paths only.

# 请求行与路径宿主读取

`Transaction::readback` 现支持精确的无键选择器 `REQUEST_LINE`、`REQUEST_FILENAME` 和 `REQUEST_BASENAME`，并复用已有请求变量投影。显式请求行保留原始字节；仅在提供协议时才合成请求行；文件名/基名沿用已解码路径投影（不含查询串）。缺失基名仍为 `None`；显式请求行借用输入，合成或解码结果为拥有数据。带键形式仍不支持。这是宿主读取 API，不代表与原生接口等价。实现前基线：规则求值已有这三种投影，但事务读取拒绝它们。测试仅使用本地合成水果路径。
