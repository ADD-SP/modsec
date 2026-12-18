# 未完成执行的有界复验

使用 `--benign-incomplete` 运行 T2843 的 36 个 Rust 未完成记录中已人工检查的
固定 16 个本地用例。该选项与其他选择选项互斥。工具将全部安装清单及本地资源
与固定发布包核对；不改动原始规则、请求或断言。这不授权执行任意清单或其他用例。

```sh
cargo build -p modsec-reference-regression-replay --locked --offline
CARGO_NET_OFFLINE=true python3 verification/modsecurity-regression/paired.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression --benign-incomplete \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/reg-followup
```

观察到断言失败或执行不完整时预期退出 1；适配器故障退出 2。禁止替换或访问外部
资源；四个远程原例仍为 held。其他未选记录明确保留为 held，不算执行成功。
隔离客户端不能创建网络套接字；本选择不执行脚本、钩子、畸形消息体、正则限额或
对抗原例。内置合成 Cookie 标签是夹具数据，不是凭据。

## 错误与观测契约

- `load_rejection_observed`：真实加载拒绝；没有运行事务阶段。
- `typed_engine_error_observed`：阶段返回公开 `TransactionError`。变体标识来自
  Rust 枚举匹配，不解析 `Display`；保留经十六进制传输的 Debug 嵌套原因与原诊断。
- `host_attachment_error_observed`：进入阶段前宿主附加数据失败；不能据此认定
  阶段已执行或引擎规则拒绝。
- `untyped_error_recorded`：旧错误证据缺乏可靠的类型原因。
- `unobserved`：没有已识别的执行结果；绝不替换为接受。

`completed`、`attempted`、`skipped` 含义不同。真实错误返回属于观测，**不代表**
事务成功、加载拒绝或虚构的 HTTP 拒绝。后续阶段仍未观测；该路径的最终状态及
完整日志谓词仍为 held。聚合覆盖保持 `incomplete_execution`，另记精确终止分类。

隔离环境现在向双方提供 `TZ=UTC` 使用的同一份真实命名 UTC TZif 文件并记录哈希。
此前缺失该文件导致八个 TIME 系列错误，不能据此认定生产时钟存在缺陷。正负控制
分别测试文件存在及人为缺失的情况。

完整观测模式还在各已到达阶段比较保留消息快照：有序规则 ID、严重级别、版本、
修订、准确度、成熟度。空快照属于已观测；缺失快照为 held。消息正文和标签另行
比较。这些字段不能证明完整日志保真。Rust TX 赋值及结构化宿主投递仍只是原始
证据，尚无等价的原版集合或渲染契约。保留审计流可用性与序列化错误；缺失流
不再比较为相等。审计原始字节相等仅供参考，不是语义兼容结论。持久化集合、
过期、捕获来源、服务端渲染和审计规范化仍未完成。

参见[实测报告](evidence/T2856/REPORT.md)及逐例索引。不宣称达到 §2.2、完整跑完
测试集、关闭 Gap 或实现完整兼容。
