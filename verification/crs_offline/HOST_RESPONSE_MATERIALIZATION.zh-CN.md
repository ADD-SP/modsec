# 默认宿主响应物化（有界范围）

`host_response_materialization.py` 仅模拟固定 Albedo 0.3.0 的应用默认分支。
在 `src/albedo-0.3.0/server/server.go` 中，`handleDefault` 在没有动态反射端点
匹配时不调用 `WriteHeader`，也不写响应体。Go `net/http` 因而采用隐式成功状态
（200）；应用本身没有设置响应头。这是上游应用结果，不是引擎干预。

模块只返回已知的上游结果 `(200、空响应体、无应用响应头)`，并明确标记未支持项。
它**不**声称精确复现可观察响应头、顺序、分帧或时间：这些取决于 Go HTTP 服务端和
Nginx 代理行为，固定源码不足以静态确定某次响应的精确结果。若阶段含显式响应字段，
模块不会将其误认成 Albedo 非反射默认分支。动态反射不在本模型范围内。

固定证据：`/opt/crs-reference/profile.json` 标明 Albedo 0.3.0 和参考栈；
`/opt/crs-reference/SHA256SUMS` 校验 `server/server.go`
（`391b146c315526b7c959e183be5f1e79afa5c8bc758ec604531db368f68090e4`）和
`host/oracle-nginx.txt`（`7d95beb71228f5b9ff963a5614f228e54ce9080669797438a3b05f7f4cf5b71a`）。
已执行完整清单校验 `sha256sum -c /opt/crs-reference/SHA256SUMS`。

离线运行聚焦自测：

```sh
python3 -m unittest discover -s verification/crs_offline -p 'test_host_response_materialization.py' -v
```

三项测试验证默认结果、显式响应边界故障和不虚构响应头。本结果不是原始 FTW 阶段
统计，也未与桥接层集成；集成后由桥接负责人运行官方阶段检查。实现完整响应头保真
仍需：固定运行栈对相关 FTW 用例的成对响应观测（含原始有序响应头字段、响应体/分帧、
协议与时序），以及每个 FTW 响应断言到这些观测的映射。
