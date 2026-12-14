# 候选观测器

此有限观测器仅对本地提供的 v1 JSON 记录执行一个可信、固定的 SecLang 源。它不是比较器、CRS runner 或就绪证明。规则源不一致、信封不受支持或类型/字节值无效时均失败关闭。引擎加载错误标记为 `rejected`；信封或能力不支持标记为 `unsupported`。事务输出中的 `stage_id` 按 `<scenario id>#<index>:derived` 派生，并不代表与 manifest 身份匹配。输出引擎阶段和公开 server logs。当前切片不生成审计输出，故审计消息为 pending。状态码取自宿主提供的响应状态。每个 scenario 状态隔离；同一 scenario 的事务共享编译后的引擎，但事务状态独立。

预检要求 `id` 为非空字符串，拒绝未知的信封/事务字段，并在运行该场景任何事务前拒绝非零 `wait_ms`。输入仅接受 version `1.1` 和 protocol scheme `http`；传给引擎的请求 protocol 为 `1.1`，响应 protocol 为 `HTTP/1.1`。包含 Connection 与 Uri 阶段。日志 message/data 同时保留 UTF-8 有损显示值和精确字节数组。这些只是投影观测；尚未独立确认协议行为符合宿主预期。

成功编译后发生阶段错误时，`load.status` 仍为 `accepted`；保留此前事务/阶段观测，并将失败阶段及剩余阶段/事务标记为 failed 或 not executed。错误观测包含引擎错误类型、上下文帧、原始显示详情、阶段及事务序号。每个已处理阶段后检查 intervention；发生破坏性干预后停止后续阶段，因此不声称已处理 logging。引擎执行错误标记为未完成，绝不伪装成断言失败。合成冒烟测试仅覆盖 phase-1 拒绝及非破坏性控制。

## 构建与自测

前置要求：Rust/Cargo、Python 3（自测使用）和 `rustfmt +nightly`。在仓库根目录，使用本地引擎 workspace 和可信本地规则进行构建和运行：

```sh
verification/crs/candidate-observer/build.sh /path/to/engine /tmp/candidate-observer
/tmp/candidate-observer /path/to/trusted-rules.conf < synthetic.jsonl
verification/crs/candidate-observer/selftest.sh /path/to/engine
```

`build.sh` 根据此源码和所提供引擎的 `Cargo.lock` 生成临时 Cargo workspace，且只添加本地适配器 package 条目。引擎依赖是其本地 `modsec` package；适配器依赖外部 crate `serde_json = 1.0.28`，该锁文件必须精确解析到此版本。Cargo build、test 和 all-target Clippy 均使用 `--locked`；使用 nightly 检查 rustfmt。离线使用时须预先填充 Cargo 缓存并设置 `CARGO_NET_OFFLINE=true`（仅 `--locked` 不会禁用 registry 访问）。不构建父级 CRS，也不修改生产源码或锁文件。引擎路径会进行 TOML 转义；使用全新且显式指定的 target 目录，不受 `CARGO_TARGET_DIR` 影响；退出时清理临时文件；输出路径和临时路径可包含空格。自测仅构建一次，并通过同一管道向可执行程序输入四行合成 JSONL（有效批次、不支持的 wait、格式错误 JSON、全新有效场景）。断言结果数量、身份/核算、派生 stage、语法错误元数据、格式错误/不支持行无事务、server-log 观测及场景状态隔离。此测试仅为合成冒烟测试。

规则文件必须可信、普通、无 include 的本地静态规则。本实现仅支持简单请求及 request/response header/body/logging 生命周期。不证明引擎/适配器等价、FTW stage 身份、审计一致性或任意规则支持。不运行语料。

## 批处理观测结果核算

可执行程序对每一行 stdin JSONL 恰好输出一条 JSON 结果，包括格式错误的 JSON（`id: null`、`input_line`、`not_processed`）。有效行保留输入场景 `id`；输出包含有序事务观测、数量、序号，以及由场景 ID 和从零开始的事务索引推导出的 `stage_id`。输入传输没有 `stage_id`，因此这是明确标注的推导关联，并非身份凭证。预检失败时不输出任何事务观测（不处理部分输入）。`load.status` 区分可信规则源已接受、带原始引擎诊断的强类型解析拒绝（`rejected`）及不支持/预检结果。

每个 status 都是输入响应状态，不是宿主未来生成的响应状态。审计观测仍为 pending/unsupported。这些只是投影观测，不是协议等价性的证明。
