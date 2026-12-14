# 原生参考回归适配器

`run_fixture.py` 通过本地 ModSecurity 3.0.17 公开 API 执行原始回归夹具；不启动监听器，也不发送网络流量。请求参数按 `processURI(uri, method, version)` 顺序传入，POST/GET 方法和协议变量有已知答案测试。

原生服务器及调试日志以 `server_log_raw_base64` 和 `debug_log_raw_base64` 字段无损保留。日志预期谓词目前归类为 `unavailable_evidence`，不会对有损 UTF-8 解码结果断言。其余未实现的夹具预期也必须明确记录为缺失证据。来源索引批处理每条记录只计入一个终态类别。

构建与测试：

```sh
g++ -std=c++17 smoke.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/ms-reference-runner
python3 -m unittest verification/reference-regression/test_runner.py
```

该适配器不是完整兼容性证明。它只在隔离本地合成/官方夹具上执行，不访问在线目标。原始规则拒绝、适配器错误、断言不匹配和缺失观测应分别报告，不可吞掉或混为一类。
