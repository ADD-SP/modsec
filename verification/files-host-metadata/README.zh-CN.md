# FILES 宿主元数据证据（T-2659）

基线：`7d6a600250497289671bb560874c830789ce7d1f`。使用未修改的
ModSecurity v3.0.17，动态库 `/usr/local/lib/libmodsecurity.so.3`。源码压缩包
校验值、编译器及工具链版本、继承的 Cargo 环境见 `environment.txt`。
未插桩；生产代码不依赖原版实现。

## 复现

在仓库根目录运行：

```sh
verification/files-host-metadata/run.sh
python3 verification/files-host-metadata/compare.py
```

`run.sh` 保存实际 C++ 编译及两端公开 API 命令。夹具仅含本地合成惰性
fruit/plum 文本、文件名标签、空字段和重复字段；无网络、检测器/安全规则或
上传文件落盘提取。读写的本地文件仅用于探针输入输出。两端各加载同一个
`probe.rules` 一次，复用规则集依次建立 POST 和全新的 GET 事务。Rust 额外收到
冲突的借用宿主标签 `fruit=host.txt`；原版无对应注入 API。永久回归还覆盖
没有宿主标签以及两个冲突宿主标签的情况。Rust 在阶段 1 前已借用请求体，
原版在请求头处理后收到请求体；这是可见性测试，不要求缓冲区内部实现一致。

修复前输出 `rust-before.stdout` 来自基线生产代码配合新公开 API 示例实际运行，
不是重建的预期值。命令为：

```sh
cargo run --locked -q -p modsec --example files_metadata_probe -- \
  verification/files-host-metadata/probe.rules \
  verification/files-host-metadata/ordinary.body \
  'multipart/form-data; boundary=fruit' host
# 在用修复版本重建该可执行文件之前：
for body in verification/files-host-metadata/*.body; do
  echo "CASE $(basename "$body")"
  target/debug/examples/files_metadata_probe \
    verification/files-host-metadata/probe.rules "$body" \
    'multipart/form-data; boundary=fruit' host
done > verification/files-host-metadata/rust-before.stdout
```

重跑旧版本时，在独立基线检出中只复制本 PR 的示例和验证夹具；生产源码保持
上述基线。修复后命令由 `run.sh` 完整给出。

## 观察与修复

- 原版阶段 1 的 FILES/FILES_NAMES 为空；请求体完成解析后在阶段 2 可见，阶段 3
  保留，新事务不泄漏。Rust 旧实现过早公开宿主标签，并在阶段 2 拼接解析标签。
- 重复字段名（含 ASCII 大小写变体）保留两个文件；指定键宏读取最新文件名，
  本组夹具的无键宏读取第一个。不同字段具有同一文件名仍计为两个条目。
  修复以解析结果为准，指定键逆序，无键采用已有 GNU 集合顺序模型。
- 零字节文件仍是文件；空文件名、空字段名、纯文本字段及空 multipart 的本组
  夹具没有 FILES 标签。
- 关闭请求体规则检查后，原版仍完成 FILES 解析并在阶段 3 可见，但不运行阶段 2
  规则。修复保留该路径的借用元数据；失败通过请求体/处理器错误状态可观察，
  不返回致命 API 错误。
- 非 multipart 的显式宿主集成保持原有即时可用和出现顺序；这不是原版注入
  等价性。公开 accessor 对 multipart 输入仍保留原始借用标签。

`native.stdout` / `rust-after.stdout` 保留原始阶段返回及消息；
`comparison.stdout` 只比较有序语义消息，不声称原版整数返回与 Rust 枚举 ABI
等价。正常夹具均成功继续；规则都是 pass/log。原版回调在调用阶段输出，Rust
调用结束后读取日志。原始返回没有被删除或归一化。

## 明确保留的差异（不计通过）

1. `filename-star.body`：原版选择扩展参数 `star.txt`，Rust 仍选择普通参数
   `first.txt`；另记 `FILES-FILENAME-STAR-001`。
2. `incomplete.body` 和 `*-missing-boundary.stdout`：原版成功返回并执行空元数据
   阶段 2 规则；Rust 返回 `RequestBodyProcessing`，跳过阶段 2。后续 FILES 都为空。
   由 `MULTIPART-TYPED-ERROR-001` / PR #1275 独立跟踪；本 PR 不改开启检查路径的
   强类型错误行为。
3. `*-off-status.stdout`：首个 POST 的状态和元数据一致（正常成功与未完成错误）。
   新 GET 的处理器错误宏原版为 `0`，Rust 为空；追加到
   `REQBODY-PROCESSOR-ERROR-001`，没有归一化为匹配。

缺少独立复验，因此 Gap 不关闭。无 CRS 执行、完整 multipart 语法、磁盘上传或
广泛兼容性结论。

## 检查

生产代码及永久回归在 `46fa4ac80d04c91e594896e972b49c483ea54c70` 使用
`clean=true` 全新容器、无预热、无 target、无 RUSTC_WRAPPER，通过 Git bundle
导入该精确提交后运行：

```sh
cargo build -p modsec --locked
cargo test -p modsec --locked --test request_body_contracts multipart
cargo test -p modsec --locked --test phase1 \
  section_2_1_get_post_get_ruleset_is_transaction_local -- --exact
```

全部通过（8 个 multipart 测试及 1 个 §2.1 GET/POST/GET 测试）。完整日志 artifact：
`517e56fa-587b-497c-884a-58e0209870ac`，SHA-256：
`28732baf8229feeff1497e5cb2750718f35edd8cc5bc9d9efabe24fbd8c0f6d5`。
其他受影响回归、fmt 和 Clippy 的命令/结果见 PR；未运行全工作区或检测器/安全测试。

## §6.4 影响对象与可达性

没有改变 unsafe 函数/块/impl、FFI 契约、trait 约束、依赖或锁文件。改变的安全对象：
`modsec::variables::file_values`、`modsec::multipart::parse_with_headers`、
`modsec::multipart::disposition_name`、
`modsec::Transaction::process_request_body_evaluate`；公开 API
`modsec::Request::with_upload_metadata` 文档也更新。名称/文件名仍借用，顺序调整
只复制描述符，不复制文件字节。Engine/Ruleset 共享、Transaction 非静态借用与
Send 契约不变。

间接可达的项目 unsafe 对象不能遗漏：

- `modsec::detector::detect_sqli(&[u8])` 内部 unsafe 块：FILES 候选值、转换与规则
  顺序可通过既有编译后操作符分发路径进入 `@detectSQLi`。
- `modsec::detector::detect_xss(&[u8])` 内部 unsafe 块：同一路径可进入 `@detectXSS`。
- `modsec::detector::{modsec_detect_sqli,modsec_detect_xss}` extern 声明及
  `crates/modsec/detector_abi.c` C 桥：由上述安全包装同步调用；签名、保留假设、
  依赖和输入切片契约不变。

源码扫描未发现项目 unsafe impl。PCRE2 等依赖内部也可经未改动的安全 API 收到规则
值；这不是新增项目 FFI 包装。全部夹具只用普通 `@eq`/`@streq`，不调用检测器。
本清单是实现侧事实，**不是安全放行结论**；独立 Safety Agent 须在发布 head 上
判断适用影响范围并提供证据。

## Garden 生命周期审查后续

公开评论 #7827174449 提供了 garden 规则，但正文展示未明确换行字节。
原存档下载返回 artifact unavailable，因此不宣称与存档字节相同。
使用相同规则、字段、文件名、内容及 Content-Type，分别构造 LF 与 CRLF：
旧版本 Rust 对 LF 返回 RequestBodyProcessing("multipart: MalformedPart")，
原版 native 发布 leaf.txt/garden；CRLF 两端一致。该结果确认换行相关差异，
但没有重现“全部 Continue 且 phase-2 日志为空”的报告。

通用解析修复接受 LF、CRLF 的边界行及头部终止，不规范化或复制正文，
名称、文件名、文本值仍借用原数据；CRLF 不计入值。不按字段、用例或规则 ID
特判，既有截断正文错误行为不变。重放命令：

    bash verification/files-host-metadata/garden.sh
    cargo test -p modsec --locked --test request_body_contracts multipart

garden-before.stdout 来自修改前 56b8e1392d567f5e1d0ae06bdb68da877be34313，
garden-after.stdout 来自修复后；脚本、规则、两种字节夹具均保留。native
程序、库与配置不变。永久回归覆盖两种换行的普通/空文件内容、阶段发布、
公开返回值、错误标志及事务隔离。先前禁用检查的错误回归已明确断言
成功与失败解析均返回 Ok(Continue)，对应 native-off-status.stdout 中
processRequestBody() == 1；本次不修改该约定。

§6.4 清单增量仅为安全函数 parse_with_headers 和新增私有切片辅助函数
strip_line_ending、split_part_headers；借用值仍可到达先前列出的下游对象。
没有新增 unsafe、FFI、依赖或生命周期契约。仍需独立逐项证据，不构成安全放行。
