# 原生参考回归适配器

`run_fixture.py` 通过本地 ModSecurity 3.0.17 公开 API 执行原始回归夹具；不启动监听器，也不发送网络流量。请求和响应通过本地管道传输。批量回放每条源记录只计入一个终态类别。

原生服务器及调试日志以 `server_log_raw_base64` 和 `debug_log_raw_base64` 无损保留。错误/服务器日志与调试日志谓词使用链接系统 `libpcre2-8` 的本地 C++ 小型适配器，匹配 v3.0.17 `modsecurity::Utils::Regex` 的 PCRE2 8 位模式；首次运行时由系统编译器和 pkg-config 编译，不新增项目依赖且不使用 unsafe。夹具表达式按 UTF-8 编码，日志字节不解码。`\\K` 已加入区分 Python `re` 的已知答案。空正则匹配成功，格式错误正则独立标记为 `malformed_input`，空日志是可用证据而非缺失证据。审计日志字节未由公开 API 提供，仍标为 `unavailable_evidence`。

构建与测试：

```sh
g++ -std=c++17 verification/reference-regression/smoke.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/ms-reference-runner
python3 -m unittest verification/reference-regression/test_runner.py
python3 verification/reference-regression/run_batch.py /opt/modsecurity-3.0.17/test/test-cases/regression
```

采用 PCRE2 重跑原始 780 条本地夹具，结果为 661 条已观测、119 条失败、0 条未处理。失败包括 43 条调试日志谓词不匹配、59 条错误/服务器日志谓词不匹配、9 条解析错误谓词不匹配及 8 条 HTTP 断言不匹配。15 条已观测记录仍有不可观测的非 HTTP 证据；26 条解析错误谓词匹配。原始 JSONL artifact `07a99dc7-1ffd-47c7-a9dd-4a67492e07c1`，SHA-256 `c5606a31da11e4659ce07c5289f5f63d14e16de07e030ecd7948a9471a95cf32`。这些统计并非通过率或兼容性证明。审计日志仍不可观测。

历史 664/116 结果已被此回放取代，不应作为当前证据。此适配器只在隔离的官方/合成本地夹具上执行，不访问在线目标；须分别报告原生规则拒绝、实际谓词不匹配、格式错误和缺失证据。
# Rust 公共 API 回放（增量）

`rust-replay` 是独立的逐行适配器，通过生产 `modsec` 公共 API 执行。
其十六进制帧 stdin 每行表示一个独立用例；每行输出对应的加载/phase-1
结果，保持输入顺序，并避免事务状态泄漏。使用
`cargo build --locked --manifest-path verification/reference-regression/rust-replay/Cargo.toml`
构建，并使用 `cargo test --locked --manifest-path
verification/reference-regression/rust-replay/Cargo.toml` 运行现有控制用例。

本增量仅为传输和 API 冒烟工具，不是完整 CRS 回放。它尚未声称支持夹具
中的规则/配置或断言。原回归清单仍由 `run_batch.py` 单独处理；不得把不支持
或不可用的输入视为通过。

### Rust 公共 Engine 批量回放

运行 `python3 verification/reference-regression/run_rust_batch.py /opt/modsecurity-3.0.17/test/test-cases/regression`，通过独立 Rust 适配器回放未修改的本地 JSON 回归记录。每条结果保留源路径/索引及完整原始记录（`original_record`）。Rust 加载拒绝与各阶段观测分别报告，均不等同于与原生实现断言兼容。请求正文 JSON 字符串块按上游方式无分隔拼接为精确 UTF-8 字节并传入 `Request`；缺失正文与已提供空正文使用不同帧标记，但当前公开引擎观测无法区分这两种输入。响应输入及 fixture 预期仍未消费。本工具不宣称完整 fixture 语义覆盖。


### Rust 适配器的回放忠实度与范围

v3.0.17 上游 JSON 回归运行器位于 `test/regression/regression.cc` 和 `regression_test.cc`。它解析 `rules` 字符串数组，将每个条目及 LF 拼接为 SecLang 源码（`update_rules_from_yajl_node`）；每项测试加载规则前还加载 `SecDebugLogLevel 9`，并按 enabled/resource 条件跳过测试。随后通过事务阶段传入客户端/服务器连接元数据、URI/方法/版本、请求头/正文和响应输入。Rust 适配器保存完整原始 JSON 文件 SHA-256、每条记录在文件中的 UTF-8 字节范围及原始 JSON 编码字节；另保存解码规则条目及 `Engine::load` 收到的精确 UTF-8 字节（条目后跟 LF）。原始 JSON 字节不是 SecLang 源码，二者明确区分。上游配置源 `SecDebugLogLevel 9\n` 也逐例记录，但**没有**传给 Rust 引擎；适配器不声称复现它、enabled/resource 跳过逻辑或其他夹具配置。正文块无分隔拼接为字节；每个解码块均在首个 NUL 处截断，以复现上游 `stringstream << YAJL_GET_STRING`。原始 JSON 块另行保留；公共 `Request` 不保留块边界。缺失正文与已提供的空数组分别编码，并通过可观察控制区分；非字符串数组等不支持形状明确报告为 `unsupported_input`。随后执行有限的方法/URI/请求头/正文请求，不会虚构缺少的设置。响应正文、连接元数据、enabled/resource 跳过门控和上游配置仍未复现。

成功的 Rust 观测标记为 `phase1_only_incomplete`；预期断言逐项保留。仅当 `expected.http_code` 且 Rust 返回 `Outcome::Deny { status, .. }` 时进行比较，记录期望/实际状态及匹配或不匹配；其他断言标记为 `not_evaluated`。实际观测以结构化字段区分 acceptance、rejection 和 diagnostic；frame 错误、规则加载拒绝、阶段执行错误采用不同协议标签，不混为规则拒绝。未修改本地清单的 780 条记录最终处置为：166 条阶段观测、581 条加载拒绝、33 条阶段执行错误（`replayed: 747`、`unsupported: 0`）。阶段执行失败保留为 `stage_execution_error`，与 frame/适配器错误区分，且不计为成功回放。774 条提供正文数组的记录中，329 条拼接后非空，214 条包含多个块，445 条拼接后为空。这些仅是输入计数，不代表兼容性结论。除上述 `Deny.status` 对应的 `http_code` 外，没有其他 fixture 断言被评估。不支持的请求/规则形状标记 `unsupported_input`。这只是记录回放覆盖，不是语义断言覆盖。请求正文已传入 Rust 请求但不保留块边界；响应输入、连接元数据、enabled/version/resource 门控、运行器的 `SecDebugLogLevel 9` 设置及非 phase-1 断言仍不可用.

成功的 Rust 观测标记为 `phase1_only_incomplete`；预期断言逐项保留。仅当 `expected.http_code` 且 Rust 返回 `Outcome::Deny { status, .. }` 时进行比较，记录期望/实际状态及匹配或不匹配；其他断言标记为 `not_evaluated`。实际观测以结构化字段区分 acceptance、rejection 和 diagnostic；frame 错误、规则加载拒绝、阶段执行错误采用不同协议标签，不混为规则拒绝。未修改本地清单的 780 条记录最终处置为：139 条 `phase1_only_incomplete`（134 条接受阶段观测、5 条拒绝阶段观测）、639 条 `rust_rejected` 加载拒绝、2 条 `stage_execution_error` 阶段执行错误；因此 `replayed: 778`、`errors: 2`、`unsupported: 0`。两条记录的来源为 `action-skip.json` 第 0、2 项，记录 SHA-256 分别为 `72d986338d56e80908d4c50d39e6860fd75d52227b47dcdd890a9c22675be895` 和 `0d1bfa13b34e985406c575ffe30c4f86ab5c7eed1415bb6c215df5fff332743b`。每项包含预期 skip-diagnostic 断言（规则 ID 分别为 2、3）及 `http_code`；各断言均为 `not_evaluated`，观测类别均为 `stage_execution_error`。此公开摘要不包含诊断负载、原始记录字段或报告句柄；未重新运行或重新分类这两项。除 `Deny.status` 对应的 `http_code` 外，没有其他 fixture 断言被评估。不支持的请求/规则形状标记为 `unsupported_input`。这只是记录回放覆盖，不是语义断言覆盖。enabled/version/resource 门控、响应输入、运行器的 `SecDebugLogLevel 9` 设置及非 phase-1 断言仍不可用；请求正文按拼接字节传入，连接元数据仅按下文所述支持。
每个预期断言均单独输出 `disposition`、显式 `mapping` 和原始 JSON 预期及现有 Rust 公共观测的来源说明。除 `http_code` 到 `Deny.status` 的明确映射外，不会因断言名称与阶段结果相似就暗中建立映射。非对象形式的预期标记为 `not_comparable`。这不是完整断言覆盖或原生运行器等价。
# 断言比较边界

当前仅支持一种有限的可观察映射：只有 Rust 公共 API 报告 `Outcome::Deny { status, .. }` 时，才将夹具的 `expected.http_code` 与拒绝状态码比较，并记录期望值、实际值及 `matched`/`mismatched`。`Continue` 不代表 HTTP 200；公共 API 未提供响应状态时，该断言仍为 `not_evaluated`。调试/审计日志及其他未映射字段均不评估。这不代表与原生运行器等价，也不代表完整执行夹具。

### 连接元数据扩展

Rust 批处理帧现可通过公开 Engine 事务 API 传递可选客户端 `ip`/`port`、服务端 `ip`/`port` 及 `request.http_version`。可选值以 `-` 表示缺失，以 `+` 加十六进制 UTF-8 字节表示存在（包括空值）；端口等数字形式仍按字符串保留。JSON 整数和小数版本 token（例如 `11`、`1.10`）均保留原始文本，不经 Python 数值规范化，字段处置也标记为已传入；布尔值不视为数字，按不支持输入拒绝。适配器不填充默认值。测试使用文档专用地址通过真实 Engine 谓词验证，并覆盖缺失版本。上游 `regression_test.cc` 将版本赋值为 `YAJL_GET_NUMBER`；此处仅记载访问器调用，不推断 YAJL 默认值或畸形值行为。其他连接对象形状或字段名会保留在源记录中，但帧适配不支持；响应/配置行为、跳过条件和未映射断言仍不在范围内。这是适配器一致性测试，不代表完整回放了全部 780 条原始记录或其断言均通过。
