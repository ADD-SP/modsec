# 本地宿主响应规划器（T-2954）

`host_response.py` 是纯离线规划适配器：不发送 HTTP 请求、不启动服务器、不提供引擎观测，也不表示完整复现 CRS 测试阶段。它将夹具显式提供的上游响应与引擎干预分开。遇到未知输入键或错误响应会明确报告，不会静默丢弃。阶段按顺序规划，但每个阶段对应独立请求事务。夹具没有覆盖响应时，Albedo 仍返回空 200；声明的本地宿主策略会规划响应头与响应体阶段，但不会向原始夹具输入补写响应字段。

## 参考源码与边界

已核对固定参考包 Albedo 0.3.0、go-ftw 2.3.0 和 connector 的 SHA-256 与 `/opt/crs-reference/SHA256SUMS` 一致。已查阅 Albedo `server/server.go` 中 `handleDefault`、`doReflect`、`decodeBody`，以及 `server/server_test.go` 的默认请求和反射响应测试。普通兜底响应为空的 200；显式反射响应采用指定状态、头和响应体，状态 0 时默认为 200。go-ftw `runner/run.go` 顺序运行阶段，并保存前一阶段响应和输入以供 follow-redirect。此处不推断任意夹具字段，也不声称实现完整重定向流程。

`host_connector.py` 仅建模固定 nginx connector 源码 `src/connector/src/ngx_http_modsecurity_module.c` 的 `ngx_http_modsecurity_process_intervention` 分支：无干预或无 URL 的 200 继续放行；URL 干预返回状态和 Location；非 200 干预返回对应状态；响应头已发送时的破坏性干预报告故障。缺失事务上下文和无效适配值也明确报告。它不执行事务、不推断拒绝响应体、不模拟 nginx 阶段。

显式响应字段格式错误时 `HostPlan.response` 为 `None`，防止调用者把错误夹具误当成默认 200。仅完全没有显式响应字段时，才会得到默认空 200。

## 限制与验证

未实现 go-ftw 完整请求序列化/默认头、Albedo 动态路由、`net/http` 自动生成的响应头、connector 连接生命周期、完整重定向跟随或 ModSecurity/nginx 阶段反馈。空 200 来源于 Albedo 源码；响应阶段是本地 `explicit_execution` 宿主策略，不证明外部 connector 的精确回调。`Date`、`Content-Length`、连接头和 connector 的停止/反馈行为仍为 held。上述控制是基于固定源码的本地已知答案测试，不是原始 CRS 阶段的成对执行，不计入原始阶段统计。

从仓库根目录运行：

```sh
python3 -m unittest discover -s verification/crs_offline -p 'test_host_response.py' -v
python3 -m unittest discover -s verification/crs_offline -p 'test_host_connector.py' -v
```
