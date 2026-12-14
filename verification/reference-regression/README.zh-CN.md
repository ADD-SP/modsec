# 原生参考回归适配器

`run_fixture.py` 通过本地 ModSecurity 3.0.17 公开 API 执行原始回归夹具；不启动监听器，也不发送网络流量。请求和响应通过本地管道传输。批量回放每条源记录只计入一个终态类别。

原生服务器及调试日志以 `server_log_raw_base64` 和 `debug_log_raw_base64` 无损保留。错误/服务器日志与调试日志的预期正则直接作用于解码后的字节，不对日志做有损 UTF-8 解码；夹具表达式按 UTF-8 编码。空正则匹配成功，格式错误正则独立标记为 `malformed_input`，空日志是可用证据而非缺失证据。审计日志字节未由公开 API 提供，仍标为 `unavailable_evidence`。

构建与测试：

```sh
g++ -std=c++17 verification/reference-regression/smoke.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/ms-reference-runner
python3 -m unittest verification/reference-regression/test_runner.py
python3 verification/reference-regression/run_batch.py /opt/modsecurity-3.0.17/test/test-cases/regression
```

原始 780 条本地夹具回放结果为 661 条已观测、119 条失败、0 条未处理。失败包括 43 条调试日志谓词不匹配、59 条错误/服务器日志谓词不匹配、9 条解析错误谓词不匹配及 8 条 HTTP 断言不匹配。15 条已观测记录仍有不可观测的非 HTTP 证据；26 条解析错误谓词匹配。重跑命令会输出逐条 JSONL，保留原始夹具、原始 base64 日志和谓词结果。这些统计并非通过率或兼容性证明。审计日志仍不可观测。

历史 664/116 结果已被此回放取代，不应作为当前证据。此适配器只在隔离的官方/合成本地夹具上执行，不访问在线目标；须分别报告原生规则拒绝、实际谓词不匹配、格式错误和缺失证据。
