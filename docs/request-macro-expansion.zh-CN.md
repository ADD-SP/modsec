# 请求宏展开

`REMOTE_HOST` 与 `REMOTE_ADDR` 一样解析为宿主提供的远端地址字节，不会执行 DNS 查询。宿主未提供该输入时，两者均缺失；该值直接借用自请求。

请求头宏的详细行为、边界、复现方式及已知限制请参阅英文文档 [Request macro expansion](request-macro-expansion.md)。
