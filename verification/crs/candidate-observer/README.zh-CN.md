# 候选观测器

此有限观测器仅对本地 v1 JSON 记录执行显式提供的可信固定 SecLang 源。它不是比较器、CRS runner 或就绪证明。规则源不一致、信封不支持或类型/字节值无效时均失败关闭。引擎加载错误标记为 `rejected`；信封或能力不支持标记为 `unsupported`。事务输出中的 `stage_id` 按 `<scenario id>#<index>:derived` 派生，并不代表与 manifest 身份匹配。输出引擎阶段和公开 server logs。当前切片不生成审计输出，故审计消息为 pending。状态码取自宿主提供的响应状态。每个 scenario 状态隔离；同一 scenario 的事务共享编译引擎，但事务状态独立。

成功编译后发生阶段错误时，`load.status` 仍为 `accepted`，保留此前事务/阶段观测，并将失败阶段及之后未执行的阶段/事务标记为 failed/not executed。错误包含引擎类型、上下文帧、原始显示详情、阶段及事务序号。

```sh
verification/crs/candidate-observer/build.sh /path/to/engine /tmp/candidate-observer
/tmp/candidate-observer /path/to/trusted-rules.conf < synthetic.jsonl
```

这是独立 `rustc` 测试工具，不是 Cargo 包；刻意不包含嵌套 `Cargo.toml` 或锁文件。引擎依赖仅为所提供引擎工作区构建出的 `modsec` 库；适配器侧 Rust 依赖仅为通过锁定的父级 `verification/crs` manifest 构建取得的 `serde_json`。构建脚本从这两个精确构建的 Cargo JSON 输出中解析产物，并使用全新的临时 target 目录；不读取或修改 `CARGO_TARGET_DIR`，退出时清理临时目录。

运行可执行的合成 JSONL CLI 自测（仅构建一次，并通过同一 stdin 管道输入三行）：

```sh
verification/crs/candidate-observer/selftest.sh /path/to/engine
```

构建脚本还会对可执行程序和测试 harness 分别运行独立 Clippy，使用与
`rustc` 相同的 `--edition=2024`、`-D warnings`、`--extern` 和依赖搜索参数。
如需单独运行格式检查，请安装 nightly 并执行：

```sh
rustfmt +nightly --check --edition=2024 verification/crs/candidate-observer/src/main.rs
```

该测试断言有效/格式错误/有效行的结果数量、身份、派生 stage ID、JSON 语法错误元数据、格式错误行没有事务执行结果，以及新场景状态隔离。此测试仅为合成冒烟测试。

构建会对两个源码树执行 `cargo build --locked`，并用源构建引擎的 `rustc --extern modsec` 链接。规则文件必须可信、普通、无 include。本实现仅支持简单请求及 request/response header/body/logging 生命周期；不证明引擎/适配器等价、FTW stage 身份、审计一致性或任意规则支持。不运行语料。
# 批处理观测结果核算

可执行程序对每一行 stdin JSONL 恰好输出一条 JSON 结果，包括格式错误的 JSON（`id: null`、`input_line`、`not_processed`）。有效行保留输入场景 `id`；输出按序提供事务观测、数量、序号，以及由场景 ID 和从零开始的事务索引推导出的 `stage_id`。传输输入没有 `stage_id`，因此这是明确标注的推导关联，不是身份证明。预检失败时不输出任何事务观测（不处理部分输入）。`load.status` 区分可信规则源已接受、带原始引擎诊断的强类型解析拒绝（`rejected`）及不支持/预检结果。引擎执行错误标记为未完成，绝不伪装成断言失败。

每个 status 都是输入响应状态，不是宿主未来生成的响应状态。每个已处理阶段后立即获取 intervention；发生破坏性干预后停止后续阶段，并不声称已处理 logging。Audit 观测仍为 pending/unsupported。合成测试覆盖 phase-1 拒绝及非破坏性控制；仅为实现冒烟测试。

预检要求 `id` 为非空字符串，拒绝未知的 envelope/transaction 字段，并在执行该场景的任一事务前拒绝非零 `wait_ms`。仅接受 version `1.1` 与 protocol scheme `http`；传给引擎的请求 protocol 为 `1.1`，响应 protocol 为 `HTTP/1.1`。观测包含 Connection 与 Uri 阶段。日志 message/data 同时保留 UTF-8 有损显示和精确字节数组。这些只是投影观测，尚未独立证明与宿主预期一致。

构建实现：`build.sh` 会依据此源码和所提供引擎的 `Cargo.lock` 生成临时 Cargo workspace，且只添加本地适配器 package 条目。该锁文件必须已解析 `serde_json` 1.0.28。Cargo build/test/Clippy 均使用 `--locked`；不构建父级 CRS，也不访问 registry。引擎路径会进行 TOML 转义，构建产物放在全新且显式指定的 target 目录，不受 `CARGO_TARGET_DIR` 影响。输出路径及临时目录可包含空格。构建检查 nightly rustfmt。
