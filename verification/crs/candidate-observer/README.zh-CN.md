# 候选观测器

此有限观测器仅对本地 v1 JSON 记录执行显式提供的可信固定 SecLang 源。它不是比较器、CRS runner 或就绪证明。规则源不一致、信封不支持或类型/字节值无效时均失败关闭。引擎加载错误标记为 `rejected`；信封或能力不支持标记为 `unsupported`。事务输出中的 `stage_id` 按 `<scenario id>#<index>:derived` 派生，并不代表与 manifest 身份匹配。输出引擎阶段和公开 server logs。当前切片不生成审计输出，故审计消息为 pending。状态码取自宿主提供的响应状态。每个 scenario 状态隔离；同一 scenario 的事务共享编译引擎，但事务状态独立。

```sh
verification/crs/candidate-observer/build.sh /path/to/engine /tmp/candidate-observer
/tmp/candidate-observer /path/to/engine /path/to/trusted-rules.conf < synthetic.jsonl
```

构建会对两个源码树执行 `cargo build --locked`，并用源构建引擎的 `rustc --extern modsec` 链接。规则文件必须可信、普通、无 include。本实现仅支持简单请求及 request/response header/body/logging 生命周期；不证明引擎/适配器等价、FTW stage 身份、审计一致性或任意规则支持。不运行语料。
